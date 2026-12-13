/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The CYW43439, a Wi-Fi and Bluetooth chip, over gSPI.
 */

#![cfg_attr(not(test), no_std)]

extern crate alloc;

mod bus;
mod chip;
mod runner;
mod wifi;
mod wire;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use devkit::device::DeviceId;
use devkit::device::netif::{self, Frames, Medium, TransmitError};
use devkit::device::wireless::wifi::{
    Bands, BoxFuture, Events, Modes, PowerSave, Result as WifiResult, ScanRecord, Securities, StationConfig,
};
use devkit::device::wireless::{self, Info};
use devkit::hal::gpio::{OutputPin, SyncOutputPin, WaitPin};
use devkit::hal::{self, Error, spi};

use runner::Shared;

/// The firmware of the chip's WLAN core and its country locale matrix, which
/// this crate has, and the NVRAM of the board.
#[derive(Clone, Copy)]
pub struct Firmware {
    pub wifi: &'static [u8],
    pub clm: &'static [u8],
    pub nvram: &'static [u8],
}

pub const CYW43439_WIFI: &[u8] = include_bytes!("../firmware/43439A0.bin");
pub const CYW43439_CLM: &[u8] = include_bytes!("../firmware/43439A0_clm.bin");

const MTU: u16 = 1500;
const NETIF_INFO: netif::Info = netif::Info { medium: Medium::Ethernet, mtu: MTU };
const GPIOS: u8 = 3;

/// The chip as a wireless device. `new` starts a thread that brings it up,
/// which takes about a second; until then, what is asked of it waits.
pub struct Cyw43 {
    shared: Arc<Shared>,
    wifi: Arc<wifi::Wifi>,
    info: Info,
}

impl Cyw43 {
    /// `select` is the chip select of the gSPI device, `power` turns the chip
    /// on while high, and `irq` is high while the chip has something for the
    /// host.
    pub fn new<B, S, P, I>(spi: spi::Device<B, S>, power: P, irq: I, firmware: Firmware) -> hal::Result<Self>
    where
        B: spi::Bus,
        S: SyncOutputPin,
        P: OutputPin,
        I: WaitPin,
    {
        let shared = Shared::new();
        runner::spawn(shared.clone(), bus::Gspi::new(spi), power, irq, firmware)?;
        Ok(Self { shared, wifi: Arc::new(wifi::Wifi::new()), info: Info { wifi: None } })
    }

    /// The station's network interface, to register first.
    pub fn station(&self) -> Station {
        Station { shared: self.shared.clone() }
    }

    /// With `station`, the station's network interface as it was registered.
    pub fn with_station(mut self, station: DeviceId) -> Self {
        self.info.wifi = Some(devkit::device::wireless::wifi::Info {
            station,
            modes: Modes::STATION,
            bands: Bands::GHZ_2_4,
            securities: Securities::OPEN | Securities::WPA2_PERSONAL | Securities::WPA3_PERSONAL,
        });
        self
    }

    /// GPIO `n` of the chip, 0 to 2, as an output.
    pub fn gpio(&self, n: u8) -> hal::Result<Gpio> {
        if n >= GPIOS {
            return Err(Error::InvalidArgument);
        }
        Ok(Gpio { shared: self.shared.clone(), mask: 1 << n })
    }

    /// The version line of the firmware.
    pub async fn firmware_version(&self) -> hal::Result<String> {
        let version = self.shared.get_var("ver", 128).await?;
        let line = version.split(|&b| b == 0 || b == b'\n').next().unwrap_or_default();
        Ok(String::from_utf8_lossy(line).into())
    }
}

impl wireless::Driver for Cyw43 {
    fn info(&self) -> &Info {
        &self.info
    }

    fn wifi(&self) -> Option<&dyn devkit::device::wireless::wifi::Driver> {
        self.info.wifi.map(|_| self as &dyn devkit::device::wireless::wifi::Driver)
    }
}

impl devkit::device::wireless::wifi::Driver for Cyw43 {
    fn attach(&self, events: Events) {
        let _ = self.shared.events.set(events);
    }

    fn start(&self) -> BoxFuture<'_, WifiResult<()>> {
        Box::pin(self.wifi.start(&self.shared))
    }

    fn stop(&self) -> BoxFuture<'_, WifiResult<()>> {
        Box::pin(self.wifi.stop(&self.shared))
    }

    fn connect<'a>(&'a self, config: &'a StationConfig<'a>) -> BoxFuture<'a, WifiResult<()>> {
        Box::pin(wifi::connect(&self.shared, config))
    }

    fn disconnect(&self) -> BoxFuture<'_, WifiResult<()>> {
        Box::pin(wifi::disconnect(&self.shared))
    }

    fn scan(&self) -> BoxFuture<'_, WifiResult<Vec<ScanRecord>>> {
        Box::pin(async {
            let found = wifi::scan(&self.shared, None).await?;
            Ok(found.iter().filter(|bss| bss.ssid().iter().any(|&b| b != 0)).map(wifi::record).collect())
        })
    }

    fn rssi(&self) -> BoxFuture<'_, WifiResult<i8>> {
        Box::pin(wifi::rssi(&self.shared))
    }

    fn set_power_save(&self, mode: PowerSave) -> BoxFuture<'_, WifiResult<()>> {
        Box::pin(self.wifi.set_power_save(&self.shared, mode))
    }
}

/// The station's network interface.
pub struct Station {
    shared: Arc<Shared>,
}

impl netif::Driver for Station {
    fn info(&self) -> &netif::Info {
        &NETIF_INFO
    }

    fn mac(&self) -> Option<[u8; 6]> {
        self.shared.mac.with(|mac| *mac)
    }

    fn transmit(&self, frame: &[u8]) -> core::result::Result<(), TransmitError> {
        if self.shared.link.with(|link| link.phase != runner::Phase::Connected) {
            return Err(TransmitError::Down);
        }
        self.shared.transmit(frame)
    }

    fn attach(&self, frames: Frames) {
        let _ = self.shared.frames.set(frames);
    }
}

/// A GPIO of the chip, set through its firmware.
pub struct Gpio {
    shared: Arc<Shared>,
    mask: u32,
}

impl OutputPin for Gpio {
    async fn set(&mut self, high: bool) -> hal::Result<()> {
        let mut value = [0; 8];
        value[..4].copy_from_slice(&self.mask.to_le_bytes());
        value[4..].copy_from_slice(&(if high { self.mask } else { 0 }).to_le_bytes());
        self.shared.set_var("gpioout", &value).await
    }
}

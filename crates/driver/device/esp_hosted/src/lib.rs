/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A Wi-Fi coprocessor that speaks esp-hosted 2.12 over SDIO.
 */

#![no_std]

extern crate alloc;

mod proto;
mod rpc;
mod transport;
mod wifi;
mod wire;

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;

use devkit::device::DeviceId;
use devkit::device::netif::{self, Frames, Medium, TransmitError};
use devkit::device::wireless::wifi::{
    Bands, BoxFuture, Events, Modes, PowerSave, Result as WifiResult, ScanRecord, Securities, StationConfig,
};
use devkit::device::wireless::{self, Info};
use devkit::hal::gpio::OutputPin;
use devkit::hal::sdmmc::{Config, Host, SharedHost};
use devkit::hal::{Error, Result};

use transport::Transport;
use wifi::Inner;
use wire::If;

const MTU: u16 = 1500;
const NETIF_INFO: netif::Info = netif::Info { medium: Medium::Ethernet, mtu: MTU };

/// The coprocessor on a slot of an SDIO host, with the pin that resets it,
/// as a wireless device. Nothing is sent to it until its Wi-Fi starts.
pub struct EspHosted<H, P> {
    inner: Arc<Inner<H, P>>,
    info: Info,
}

impl<H: Host, P: OutputPin> EspHosted<H, P> {
    /// `reset` holds the coprocessor in reset while low.
    pub fn new(host: &Arc<SharedHost<H>>, slot: Config, reset: P) -> Self {
        let transport = Arc::new(Transport::new(host, slot, reset));
        let inner = Arc::new(Inner::new(transport.clone()));
        transport.set_receivers(inner.clone());
        Self { inner, info: Info { wifi: None } }
    }

    /// The station's network interface, to register first.
    pub fn station(&self) -> Station<H, P> {
        Station { inner: self.inner.clone() }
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

    /// The firmware of the coprocessor: major, minor and patch. Starts the link
    /// if it is not up.
    pub async fn firmware_version(&self) -> Result<(u32, u32, u32)> {
        self.inner.firmware_version().await
    }

    /// Makes the coprocessor send its log, which goes to the console line by
    /// line, if its firmware can. `Unsupported` otherwise, and `Closed` before
    /// the link is up.
    pub async fn set_log_forwarding(&self, enable: bool) -> Result<()> {
        let transport = &self.inner.transport;
        if !transport.ready() {
            return Err(Error::Closed);
        }
        if transport.ext_caps() & wire::EXT_CAP_LOG == 0 {
            return Err(Error::Unsupported);
        }
        let event = [wire::PRIV_EVENT_EXT_CTRL, 3, wire::TLV_CTRL_LOG, 1, u8::from(enable)];
        transport.send(If::Priv, 0, &event).await
    }
}

impl<H: Host, P: OutputPin> wireless::Driver for EspHosted<H, P> {
    fn info(&self) -> &Info {
        &self.info
    }

    fn wifi(&self) -> Option<&dyn devkit::device::wireless::wifi::Driver> {
        self.info.wifi.map(|_| self as &dyn devkit::device::wireless::wifi::Driver)
    }
}

impl<H: Host, P: OutputPin> devkit::device::wireless::wifi::Driver for EspHosted<H, P> {
    fn attach(&self, events: Events) {
        self.inner.attach_events(events);
    }

    fn start(&self) -> BoxFuture<'_, WifiResult<()>> {
        Box::pin(async { self.inner.start().await.map_err(wifi::error) })
    }

    fn stop(&self) -> BoxFuture<'_, WifiResult<()>> {
        Box::pin(async { self.inner.stop().await.map_err(wifi::error) })
    }

    fn connect<'a>(&'a self, config: &'a StationConfig<'a>) -> BoxFuture<'a, WifiResult<()>> {
        Box::pin(async { self.inner.connect(config).await.map_err(wifi::error) })
    }

    fn disconnect(&self) -> BoxFuture<'_, WifiResult<()>> {
        Box::pin(async { self.inner.disconnect().await.map_err(wifi::error) })
    }

    fn scan(&self) -> BoxFuture<'_, WifiResult<Vec<ScanRecord>>> {
        Box::pin(async { self.inner.scan().await.map_err(wifi::error) })
    }

    fn rssi(&self) -> BoxFuture<'_, WifiResult<i8>> {
        Box::pin(async { self.inner.rssi().await.map_err(wifi::error) })
    }

    fn set_power_save(&self, mode: PowerSave) -> BoxFuture<'_, WifiResult<()>> {
        Box::pin(async move { self.inner.set_power_save(mode).await.map_err(wifi::error) })
    }
}

/// The station's network interface.
pub struct Station<H, P> {
    inner: Arc<Inner<H, P>>,
}

impl<H: Host, P: OutputPin> netif::Driver for Station<H, P> {
    fn info(&self) -> &netif::Info {
        &NETIF_INFO
    }

    fn mac(&self) -> Option<[u8; 6]> {
        self.inner.mac()
    }

    fn transmit(&self, frame: &[u8]) -> core::result::Result<(), TransmitError> {
        if !self.inner.is_connected() {
            return Err(TransmitError::Down);
        }
        self.inner.transport.try_send(frame)
    }

    fn attach(&self, frames: Frames) {
        self.inner.attach_frames(frames);
    }
}

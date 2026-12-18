/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * An IEEE 802.11 station on a soft MAC: see README.md.
 */

#![cfg_attr(not(test), no_std)]

extern crate alloc;

mod block_ack;
mod frame;
mod regulatory;
mod station;
#[cfg(test)]
mod tests;
mod tkip;

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use devkit::device::DeviceId;
use devkit::device::netif::{self, Frames, Medium, TransmitError};
use devkit::device::wireless::wifi::{
    Auth, Bands, Bandwidth, BoxFuture, Country, Events, Modes, PowerSave, Result as WifiResult, Roaming, ScanRecord,
    Securities, StationConfig,
};
use devkit::device::wireless::{self, Info};
use devkit::hal::wlan::Mac;

use station::{Inner, boxed};

const NETIF_INFO: netif::Info = netif::Info { medium: Medium::Ethernet, mtu: 1500 };

/// The radio of a soft MAC as a wireless device, with Wi-Fi as a station.
pub struct Radio<M: Mac> {
    inner: Arc<Inner<M>>,
    info: Info,
}

impl<M: Mac> Radio<M> {
    /// `random` fills a buffer with random bytes, as the keys need.
    pub fn new(mac: M, random: fn(&mut [u8])) -> Self {
        Self { inner: Inner::new(mac, random), info: Info { wifi: None } }
    }

    /// The station's network interface, to register first.
    pub fn station(&self) -> Station<M> {
        Station { inner: self.inner.clone() }
    }

    /// With `station`, the station's network interface as it was registered.
    pub fn with_station(mut self, station: DeviceId) -> Self {
        self.info.wifi = Some(devkit::device::wireless::wifi::Info {
            station,
            modes: Modes::STATION,
            bands: Bands::GHZ_2_4,
            securities: Securities::OPEN
                | Securities::WPA_PERSONAL
                | Securities::WPA2_PERSONAL
                | Securities::WPA3_PERSONAL,
        });
        self
    }
}

impl<M: Mac> wireless::Driver for Radio<M> {
    fn info(&self) -> &Info {
        &self.info
    }

    fn wifi(&self) -> Option<&dyn devkit::device::wireless::wifi::Driver> {
        self.info.wifi.map(|_| self as &dyn devkit::device::wireless::wifi::Driver)
    }
}

impl<M: Mac> devkit::device::wireless::wifi::Driver for Radio<M> {
    fn attach(&self, events: Events) {
        let _ = self.inner.events.set(events);
    }

    fn start(&self) -> BoxFuture<'_, WifiResult<()>> {
        boxed(self.inner.work(|inner| async move { inner.start().await }))
    }

    fn stop(&self) -> BoxFuture<'_, WifiResult<()>> {
        boxed(self.inner.work(|inner| async move { inner.stop().await }))
    }

    fn connect<'a>(&'a self, config: &'a StationConfig<'a>) -> BoxFuture<'a, WifiResult<()>> {
        let ssid = config.ssid.to_vec();
        let password = match config.auth {
            Auth::Open => None,
            Auth::Password(password) => Some(String::from(password)),
        };
        let (bssid, channel) = (config.bssid, config.channel);
        boxed(self.inner.work(move |inner| async move {
            let auth = password.as_deref().map_or(Auth::Open, Auth::Password);
            inner.connect(&StationConfig { ssid: &ssid, auth, bssid, channel }).await
        }))
    }

    fn disconnect(&self) -> BoxFuture<'_, WifiResult<()>> {
        boxed(self.inner.work(|inner| async move { inner.disconnect().await }))
    }

    fn scan(&self) -> BoxFuture<'_, WifiResult<Vec<ScanRecord>>> {
        boxed(self.inner.work(|inner| async move { inner.scan().await }))
    }

    fn rssi(&self) -> BoxFuture<'_, WifiResult<i8>> {
        boxed(async { self.inner.rssi() })
    }

    fn set_power_save(&self, mode: PowerSave) -> BoxFuture<'_, WifiResult<()>> {
        self.inner.set_power_save(mode);
        boxed(async { Ok(()) })
    }

    fn set_country(&self, country: Country) -> BoxFuture<'_, WifiResult<()>> {
        let result = self.inner.set_country(country);
        boxed(async move { result })
    }

    fn set_bandwidth(&self, bandwidth: Bandwidth) -> BoxFuture<'_, WifiResult<()>> {
        self.inner.set_bandwidth(bandwidth);
        boxed(async { Ok(()) })
    }

    fn set_roaming(&self, roaming: Option<Roaming>) -> BoxFuture<'_, WifiResult<()>> {
        self.inner.set_roaming(roaming);
        boxed(async { Ok(()) })
    }
}

/// The station's network interface.
pub struct Station<M: Mac> {
    inner: Arc<Inner<M>>,
}

impl<M: Mac> netif::Driver for Station<M> {
    fn info(&self) -> &netif::Info {
        &NETIF_INFO
    }

    fn mac(&self) -> Option<[u8; 6]> {
        Some(self.inner.mac.address())
    }

    fn transmit(&self, frame: &[u8]) -> core::result::Result<(), TransmitError> {
        self.inner.transmit(frame)
    }

    fn attach(&self, frames: Frames) {
        let _ = self.inner.frames.set(frames);
    }
}

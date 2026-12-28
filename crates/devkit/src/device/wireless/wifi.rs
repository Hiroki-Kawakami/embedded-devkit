/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::future::Future;
use core::pin::Pin;
use core::sync::atomic::{AtomicBool, Ordering};

use super::{Info as WirelessInfo, Wireless};
use crate::device::netif::Netif;
use crate::device::{self, DeviceId, Watch, spawn};
use crate::executor::timeout;
use crate::hal;
use crate::sync::{Mutex, OnceLock, Signal, Spinlock};
use crate::time::Duration;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
const DISCONNECT_WAIT: Duration = Duration::from_secs(2);

crate::bitflags! {
    pub struct Modes: u8 {
        const STATION = 1 << 0;
        const ACCESS_POINT = 1 << 1;
    }
}

crate::bitflags! {
    pub struct Bands: u8 {
        const GHZ_2_4 = 1 << 0;
        const GHZ_5 = 1 << 1;
        const GHZ_6 = 1 << 2;
    }
}

crate::bitflags! {
    /// What a network may use for a radio to join it.
    pub struct Securities: u8 {
        const OPEN = 1 << 0;
        const WPA2_PERSONAL = 1 << 1;
        const WPA3_PERSONAL = 1 << 2;
        const WPA_PERSONAL = 1 << 3;
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Info {
    /// The network interface of the station.
    pub station: DeviceId,
    pub modes: Modes,
    pub bands: Bands,
    pub securities: Securities,
}

/// What a network uses, as a scan sees it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Security {
    Open,
    Wep,
    WpaPersonal,
    /// WPA2, or WPA and WPA2.
    Wpa2Personal,
    /// WPA3, or WPA2 and WPA3.
    Wpa3Personal,
    Enterprise,
    Other,
}

impl Security {
    /// Of `Securities`, what it takes to join such a network.
    pub fn needs(self) -> Option<Securities> {
        match self {
            Self::Open => Some(Securities::OPEN),
            Self::WpaPersonal => Some(Securities::WPA_PERSONAL),
            Self::Wpa2Personal => Some(Securities::WPA2_PERSONAL),
            Self::Wpa3Personal => Some(Securities::WPA3_PERSONAL),
            _ => None,
        }
    }
}

/// An access point that a scan saw.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ScanRecord {
    pub ssid: Vec<u8>,
    pub bssid: [u8; 6],
    pub channel: u8,
    pub rssi: i8,
    pub security: Security,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Auth<'a> {
    Open,
    /// WPA, WPA2 or WPA3 personal, the strongest the network offers.
    Password(&'a str),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StationConfig<'a> {
    pub ssid: &'a [u8],
    pub auth: Auth<'a>,
    pub bssid: Option<[u8; 6]>,
    pub channel: Option<u8>,
}

impl<'a> StationConfig<'a> {
    /// Open if `password` is empty.
    pub fn new(ssid: &'a str, password: &'a str) -> Self {
        let auth = if password.is_empty() { Auth::Open } else { Auth::Password(password) };
        Self { ssid: ssid.as_bytes(), auth, bssid: None, channel: None }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DisconnectReason {
    NotFound,
    AuthFailed,
    /// The network was there, and then was not.
    Lost,
    Requested,
    /// The radio's own code.
    Other(u16),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PowerSave {
    /// Always listening.
    None,
    /// Wakes for each DTIM beacon.
    #[default]
    Min,
    /// Wakes at the listen interval.
    Max,
}

/// The widest channel that the radio joins with, where the network and the
/// rules allow it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Bandwidth {
    #[default]
    Mhz20,
    Mhz40,
}

/// When and how the radio moves to another AP of the network it joined.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Roaming {
    /// Below this RSSI, in dBm, it looks for any stronger AP; after each look,
    /// it waits for one `rssi_offset` dB lower, until the RSSI is back above.
    pub low_rssi: Option<i8>,
    pub rssi_offset: u8,
    /// Below this RSSI, every `scan_interval`, it looks for an AP stronger by
    /// `better_by` dB.
    pub scan_below: Option<i8>,
    pub scan_interval: Duration,
    pub better_by: u8,
    /// After it joins an AP or tries to move, before it looks again.
    pub backoff: Duration,
    /// Where the AP manages transitions (802.11v), it asks the AP where to go
    /// once and this many more times, then goes by itself once.
    pub assisted_retries: u8,
    /// It goes by itself; where the AP manages transitions, after the AP did
    /// not move it.
    pub legacy: bool,
    /// How often it asks the AP for its neighbors (802.11k).
    pub neighbor_reports: Option<Duration>,
}

impl Default for Roaming {
    fn default() -> Self {
        Self {
            low_rssi: Some(-60),
            rssi_offset: 5,
            scan_below: Some(-50),
            scan_interval: Duration::from_secs(30),
            better_by: 15,
            backoff: Duration::from_secs(15),
            assisted_retries: 2,
            legacy: true,
            neighbor_reports: None,
        }
    }
}

/// Whose rules the radio follows: the channels it may transmit on and the
/// most power. A country is its ISO 3166 code.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Country(pub [u8; 2]);

impl Country {
    /// Those of the access point it joins, from its beacons, and rules that
    /// hold everywhere before that.
    pub const AUTO: Self = Self([0; 2]);
    pub const JP: Self = Self(*b"JP");
    pub const US: Self = Self(*b"US");
    pub const CN: Self = Self(*b"CN");
    pub const KR: Self = Self(*b"KR");
    pub const TW: Self = Self(*b"TW");
    pub const GB: Self = Self(*b"GB");
    pub const DE: Self = Self(*b"DE");
    pub const FR: Self = Self(*b"FR");
    pub const CA: Self = Self(*b"CA");
    pub const AU: Self = Self(*b"AU");

    pub const fn new(code: [u8; 2]) -> Self {
        Self(code)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Stopped,
    Disconnected(Option<DisconnectReason>),
    Connecting,
    Connected { bssid: [u8; 6], channel: u8 },
}

/// A change of the state of a device's Wi-Fi.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Event {
    pub state: State,
    pub device: DeviceId,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    /// The radio is not started.
    Stopped,
    NotConnected,
    NotFound,
    AuthFailed,
    /// Disconnected while joining, for another reason.
    Rejected(DisconnectReason),
    /// Joining had no outcome in time.
    Timeout,
    InvalidArgument,
    Unsupported,
    /// The device was removed.
    Removed,
    /// The hardware that drives the radio failed.
    Hardware(hal::Error),
}

pub type Result<T> = core::result::Result<T, Error>;

impl From<hal::Error> for Error {
    fn from(error: hal::Error) -> Self {
        Self::Hardware(error)
    }
}

/// Handles call one of these at a time, and only `start`, `set_power_save`,
/// `set_country` and `set_bandwidth` while the radio is stopped.
pub trait Driver: Send + Sync {
    /// Called once, as the device is registered, with what it reports to.
    fn attach(&self, events: Events);

    /// A started radio is not an error.
    fn start(&self) -> BoxFuture<'_, Result<()>>;

    /// Leaves the network and stops the radio.
    fn stop(&self) -> BoxFuture<'_, Result<()>>;

    /// Asks to join, and returns: the outcome goes to `Events`.
    fn connect<'a>(&'a self, config: &'a StationConfig<'a>) -> BoxFuture<'a, Result<()>>;

    fn disconnect(&self) -> BoxFuture<'_, Result<()>>;

    /// Returns once the scan is done. Hidden networks are left out.
    fn scan(&self) -> BoxFuture<'_, Result<Vec<ScanRecord>>>;

    /// Of the network it joined.
    fn rssi(&self) -> BoxFuture<'_, Result<i8>>;

    /// Kept while the radio is stopped.
    fn set_power_save(&self, mode: PowerSave) -> BoxFuture<'_, Result<()>>;

    /// Kept while the radio is stopped, and used from the next scan or
    /// connection. `InvalidArgument` for a country whose rules it does not
    /// know.
    fn set_country(&self, _country: Country) -> BoxFuture<'_, Result<()>> {
        Box::pin(async { Err(Error::Unsupported) })
    }

    /// Kept while the radio is stopped, and used from the next connection.
    fn set_bandwidth(&self, _bandwidth: Bandwidth) -> BoxFuture<'_, Result<()>> {
        Box::pin(async { Err(Error::Unsupported) })
    }

    /// `None` stays with the AP joined. Takes effect at once, and is kept while
    /// the radio is stopped.
    fn set_roaming(&self, _roaming: Option<Roaming>) -> BoxFuture<'_, Result<()>> {
        Box::pin(async { Err(Error::Unsupported) })
    }
}

/// What a driver reports to, from a thread. Ignored while the radio is
/// stopped.
pub struct Events(Arc<Radio>);

impl Events {
    pub(super) fn new(radio: Arc<Radio>) -> Self {
        Self(radio)
    }

    pub fn connected(&self, bssid: [u8; 6], channel: u8) {
        self.0.reported(State::Connected { bssid, channel });
    }

    pub fn disconnected(&self, reason: DisconnectReason) {
        self.0.reported(State::Disconnected(Some(reason)));
    }
}

pub(super) struct Radio {
    device: OnceLock<DeviceId>,
    state: Spinlock<State>,
    reported: Signal<State>,
    operations: Mutex<()>,
    subscribers: Mutex<Vec<Arc<Subscriber>>>,
}

impl Radio {
    pub(super) fn new() -> Arc<Self> {
        Arc::new(Self {
            device: OnceLock::new(),
            state: Spinlock::new(State::Stopped),
            reported: Signal::new(),
            operations: Mutex::new(()),
            subscribers: Mutex::new(Vec::new()),
        })
    }

    pub(super) fn bind(&self, device: DeviceId) {
        let _ = self.device.set(device);
    }

    fn state(&self) -> State {
        self.state.with(|state| *state)
    }

    fn reported(self: &Arc<Self>, state: State) {
        if self.update(|now| (now != State::Stopped).then_some(state)) {
            self.reported.signal(state);
        }
    }

    fn set(self: &Arc<Self>, state: State) {
        self.update(|_| Some(state));
    }

    /// Whether it changed.
    fn update(self: &Arc<Self>, f: impl FnOnce(State) -> Option<State>) -> bool {
        let changed = self.state.with(|now| match f(*now) {
            Some(state) if state != *now => {
                *now = state;
                Some(state)
            }
            _ => None,
        });
        let Some(state) = changed else { return false };
        if let Some(&device) = self.device.get() {
            let radio = self.clone();
            spawn(async move {
                let event = Event { state, device };
                let subscribers = radio.subscribers.lock().clone();
                for subscriber in subscribers {
                    let mut callback = subscriber.callback.lock();
                    if subscriber.active.load(Ordering::Acquire) {
                        callback(&event);
                    }
                }
            });
        }
        true
    }
}

type Callback = dyn FnMut(&Event) + Send;

pub(super) struct Subscriber {
    select: Box<dyn Fn(&WirelessInfo) -> bool + Send + Sync>,
    callback: Mutex<Box<Callback>>,
    /// Changes queued before the subscription was dropped do not call it.
    active: AtomicBool,
    devices: Mutex<Vec<Wireless>>,
}

fn attach(subscriber: &Arc<Subscriber>, wireless: &Wireless) {
    let Some(radio) = wireless.radio() else { return };
    if !(subscriber.select)(wireless.info()) {
        return;
    }
    radio.subscribers.lock().push(subscriber.clone());
    subscriber.devices.lock().push(wireless.clone());
}

fn detach(subscriber: &Arc<Subscriber>, wireless: &Wireless) {
    if let Some(radio) = wireless.radio() {
        radio.subscribers.lock().retain(|s| !Arc::ptr_eq(s, subscriber));
    }
}

/// Stops the callback when dropped. Once that returns, it is not called any
/// more.
pub struct Subscription {
    subscriber: Arc<Subscriber>,
    watch: Option<Watch>,
}

impl Drop for Subscription {
    fn drop(&mut self) {
        drop(self.watch.take());
        let devices = core::mem::take(&mut *self.subscriber.devices.lock());
        for wireless in devices {
            detach(&self.subscriber, &wireless);
        }
        self.subscriber.active.store(false, Ordering::Release);
        drop(self.subscriber.callback.lock());
    }
}

/// The Wi-Fi of a wireless device.
#[derive(Clone)]
pub struct Wifi {
    wireless: Wireless,
}

impl Wifi {
    pub(super) fn new(wireless: Wireless) -> Self {
        Self { wireless }
    }

    /// That of the first device with Wi-Fi.
    pub fn first() -> Option<Self> {
        Wireless::find(super::has_wifi()).next().and_then(|wireless| wireless.wifi())
    }

    /// Calls `callback` with each change of state of the devices `select` is
    /// true for, also of those registered later. It runs on the thread of the
    /// drivers, so it has to be short, must not wait, and must not subscribe or
    /// drop a subscription.
    pub fn subscribe(
        select: impl Fn(&WirelessInfo) -> bool + Send + Sync + 'static,
        callback: impl FnMut(&Event) + Send + 'static,
    ) -> Subscription {
        let subscriber = Arc::new(Subscriber {
            select: Box::new(select),
            callback: Mutex::new(Box::new(callback)),
            active: AtomicBool::new(true),
            devices: Mutex::new(Vec::new()),
        });
        let watched = subscriber.clone();
        let watch = Wireless::watch(move |wireless, event| match event {
            device::Event::DeviceAdded => attach(&watched, wireless),
            device::Event::DeviceRemoved => {
                watched.devices.lock().retain(|device| device.id() != wireless.id());
                detach(&watched, wireless);
            }
            _ => {}
        });
        Subscription { subscriber, watch: Some(watch) }
    }

    pub fn device(&self) -> &Wireless {
        &self.wireless
    }

    pub fn info(&self) -> &Info {
        match &self.wireless.info().wifi {
            Some(info) => info,
            None => unreachable!(),
        }
    }

    /// The network interface of the station.
    pub fn station(&self) -> Option<Netif> {
        Netif::with_id(self.info().station)
    }

    pub fn state(&self) -> State {
        self.radio().state()
    }

    /// Returns once the radio runs. A started radio is not an error.
    pub async fn start(&self) -> Result<()> {
        let _operation = self.radio().operations.lock_async().await;
        if self.state() != State::Stopped {
            return Ok(());
        }
        self.driver()?.start().await?;
        self.radio().set(State::Disconnected(None));
        Ok(())
    }

    /// Leaves the network and stops the radio.
    pub async fn stop(&self) -> Result<()> {
        let _operation = self.radio().operations.lock_async().await;
        if self.state() == State::Stopped {
            return Ok(());
        }
        self.driver()?.stop().await?;
        self.radio().set(State::Stopped);
        Ok(())
    }

    /// The access points in range.
    pub async fn scan(&self) -> Result<Vec<ScanRecord>> {
        let _operation = self.radio().operations.lock_async().await;
        if self.state() == State::Stopped {
            return Err(Error::Stopped);
        }
        self.driver()?.scan().await
    }

    /// Of the network it joined, in dBm.
    pub async fn rssi(&self) -> Result<i8> {
        let _operation = self.radio().operations.lock_async().await;
        match self.state() {
            State::Stopped => Err(Error::Stopped),
            State::Connected { .. } => self.driver()?.rssi().await,
            _ => Err(Error::NotConnected),
        }
    }

    /// Returns once it joined the network, leaving the one it is in first.
    /// `InvalidArgument` for an SSID longer than 32 bytes, a password longer
    /// than 64, or one shorter than 8.
    pub async fn connect(&self, config: &StationConfig<'_>) -> Result<()> {
        if config.ssid.len() > 32 {
            return Err(Error::InvalidArgument);
        }
        if let Auth::Password(password) = config.auth
            && !(8..=64).contains(&password.len())
        {
            return Err(Error::InvalidArgument);
        }
        let _operation = self.radio().operations.lock_async().await;
        let driver = self.driver()?;
        match self.state() {
            State::Stopped => return Err(Error::Stopped),
            State::Disconnected(_) => {}
            _ => self.leave().await?,
        }
        let radio = self.radio();
        radio.reported.try_take();
        radio.set(State::Connecting);
        if let Err(error) = driver.connect(config).await {
            radio.update(|now| (now == State::Connecting).then_some(State::Disconnected(None)));
            return Err(error);
        }
        let outcome = timeout(CONNECT_TIMEOUT, async {
            loop {
                match radio.reported.wait_async().await {
                    State::Connected { .. } => return Ok(()),
                    State::Connecting => {}
                    State::Stopped => return Err(Error::Stopped),
                    State::Disconnected(reason) => {
                        return Err(match reason {
                            Some(DisconnectReason::NotFound) => Error::NotFound,
                            Some(DisconnectReason::AuthFailed) => Error::AuthFailed,
                            other => Error::Rejected(other.unwrap_or(DisconnectReason::Other(0))),
                        });
                    }
                }
            }
        })
        .await;
        match outcome {
            Ok(result) => result,
            Err(_) => {
                let _ = driver.disconnect().await;
                radio.update(|now| (now == State::Connecting).then_some(State::Disconnected(None)));
                Err(Error::Timeout)
            }
        }
    }

    pub async fn disconnect(&self) -> Result<()> {
        let _operation = self.radio().operations.lock_async().await;
        self.leave().await
    }

    /// Kept while the radio is stopped.
    pub async fn set_power_save(&self, mode: PowerSave) -> Result<()> {
        let _operation = self.radio().operations.lock_async().await;
        self.driver()?.set_power_save(mode).await
    }

    /// Kept while the radio is stopped, and used from the next scan or
    /// connection.
    pub async fn set_country(&self, country: Country) -> Result<()> {
        let _operation = self.radio().operations.lock_async().await;
        self.driver()?.set_country(country).await
    }

    /// Kept while the radio is stopped, and used from the next connection.
    pub async fn set_bandwidth(&self, bandwidth: Bandwidth) -> Result<()> {
        let _operation = self.radio().operations.lock_async().await;
        self.driver()?.set_bandwidth(bandwidth).await
    }

    /// `None`, the default, stays with the AP joined. Once it moves, the state
    /// is `Connected` with the new AP; the network interface stays up.
    pub async fn set_roaming(&self, roaming: Option<Roaming>) -> Result<()> {
        let _operation = self.radio().operations.lock_async().await;
        self.driver()?.set_roaming(roaming).await
    }

    async fn leave(&self) -> Result<()> {
        if self.state() == State::Stopped {
            return Ok(());
        }
        let radio = self.radio();
        radio.reported.try_take();
        self.driver()?.disconnect().await?;
        let _ = timeout(DISCONNECT_WAIT, async {
            while !matches!(radio.reported.wait_async().await, State::Disconnected(_) | State::Stopped) {}
        })
        .await;
        radio.update(|now| match now {
            State::Stopped | State::Disconnected(_) => None,
            _ => Some(State::Disconnected(Some(DisconnectReason::Requested))),
        });
        Ok(())
    }

    fn radio(&self) -> &Arc<Radio> {
        match self.wireless.radio() {
            Some(radio) => radio,
            None => unreachable!(),
        }
    }

    fn driver(&self) -> Result<&dyn Driver> {
        if self.wireless.is_removed() {
            return Err(Error::Removed);
        }
        match self.wireless.wifi_driver() {
            Some(driver) => Ok(driver),
            None => unreachable!(),
        }
    }
}

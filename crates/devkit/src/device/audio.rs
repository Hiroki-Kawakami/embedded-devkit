/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Audio outputs that play PCM, with the speakers and jacks behind them.
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::any::Any;
use core::future::{Future, poll_fn};
use core::ops::RangeInclusive;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};

use super::registry::{self, Cast, Entry, Task};
use super::{Device, DeviceClass, DeviceId, Error, Event, Result};
use crate::executor::{block_on, join, sleep, timeout};
use crate::math::round;
use crate::sync::{Mutex, OnceLock, Signal, Spinlock};
use crate::time::Duration;

mod detect;

pub use detect::{PinDetect, Polled, Waited};

/// How long the outputs wait for a routing to tell what is connected.
const DETECT_TIMEOUT: Duration = Duration::from_secs(1);
const RETRY: Duration = Duration::from_millis(500);

/// How a sample is in memory, little-endian.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sample {
    S16,
    /// In 3 bytes.
    S24,
    /// Of 24 bits, in the upper ones, or of 32.
    S32,
}

impl Sample {
    pub const fn bytes(self) -> usize {
        match self {
            Self::S16 => 2,
            Self::S24 => 3,
            Self::S32 => 4,
        }
    }
}

/// Of interleaved PCM.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Format {
    pub rate: u32,
    pub sample: Sample,
    pub channels: u8,
}

impl Format {
    pub const fn frame_bytes(&self) -> usize {
        self.sample.bytes() * self.channels as usize
    }
}

crate::bitflags! {
    pub struct Samples: u8 {
        const S16 = 1 << Sample::S16 as u8;
        const S24 = 1 << Sample::S24 as u8;
        const S32 = 1 << Sample::S32 as u8;
    }
}

crate::bitflags! {
    /// Numbers of channels. Those above 2 are made with `of`.
    pub struct Channels: u8 {
        const MONO = 1 << 0;
        const STEREO = 1 << 1;
    }
}

impl Channels {
    /// `count` from 1 to 8; empty for others.
    pub const fn of(count: u8) -> Self {
        if matches!(count, 1..=8) { Self::from_bits_retain(1 << (count - 1)) } else { Self::empty() }
    }
}

/// Formats that a device plays: any combination of these.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FormatRange {
    pub rates: RangeInclusive<u32>,
    pub samples: Samples,
    pub channels: Channels,
}

impl FormatRange {
    pub fn contains(&self, format: &Format) -> bool {
        let channels = Channels::of(format.channels);
        self.rates.contains(&format.rate)
            && self.samples.contains(Samples::from_bits_retain(1 << format.sample as u8))
            && !channels.is_empty()
            && self.channels.contains(channels)
    }
}

crate::bitflags! {
    /// What the sound of a device comes out of.
    pub struct Outputs: u8 {
        const SPEAKER = 1 << 0;
        const HEADPHONE = 1 << 1;
    }
}

/// A gain in the hardware.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Gain {
    pub min_db: f32,
    pub max_db: f32,
    pub step_db: f32,
    /// Changes gradually, not at once.
    pub fades: bool,
}

/// A mute in the hardware.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Mute {
    /// Changes gradually, not at once.
    pub fades: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Info {
    pub formats: Vec<FormatRange>,
    pub outputs: Outputs,
    /// Those of `outputs` that the device knows whether they are connected.
    pub detectable: Outputs,
    /// Those of `outputs` that cannot be turned off on their own.
    pub always_on: Outputs,
    pub gain: Option<Gain>,
    pub mute: Option<Mute>,
}

impl Info {
    pub fn supports(&self, format: &Format) -> bool {
        self.formats.iter().any(|range| range.contains(format))
    }

    fn check(&self) -> Result<()> {
        let outputs = !self.outputs.is_empty()
            && self.outputs.contains(self.detectable)
            && self.outputs.contains(self.always_on);
        let gain = self.gain.is_none_or(|gain| gain.min_db <= gain.max_db && gain.step_db > 0.0);
        if outputs && gain { Ok(()) } else { Err(Error::InvalidArgument) }
    }
}

/// Which outputs play.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Selection {
    /// Those known to be connected if there are any, else those that are not
    /// `detectable`.
    #[default]
    Auto,
    /// These, whatever is connected.
    Fixed(Outputs),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct StreamConfig {
    pub format: Format,
    /// 0 on a device without a `gain`.
    pub gain_db: f32,
    /// False on a device without a `mute`.
    pub muted: bool,
}

/// What there is to play on, and how that is switched.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OutputRoutingInfo {
    pub outputs: Outputs,
    /// Those of `outputs` that `run` tells whether they are connected.
    pub detectable: Outputs,
    /// Those of `outputs` that cannot be turned off on their own.
    pub always_on: Outputs,
}

/// What is behind a driver, which only a board knows.
pub trait OutputRouting: Send + Sync + 'static {
    const INFO: OutputRoutingInfo;

    /// Turns on `on`, and all others off that are not `always_on`. Called one
    /// at a time, and in turn with the driver. If it is dropped before it
    /// finishes, it is called again.
    fn set(&self, on: Outputs) -> impl Future<Output = Result<()>> + Send;

    /// Runs on the drivers' thread while the device is registered, and tells
    /// `jack` which of the `detectable` outputs are connected, first as it
    /// starts.
    fn run(&self, jack: &Jack) -> impl Future<Output = ()> + Send {
        let _ = jack;
        async {}
    }
}

/// Its futures, but for `drain`, are called one at a time. They may be dropped
/// before they finish; what they did is then done again, or undone by `close`.
pub trait Driver: Send + Sync + 'static {
    /// Asked for once, as the device is registered, as are `gain` and `mute`.
    fn formats(&self) -> Vec<FormatRange>;

    fn gain(&self) -> Option<Gain> {
        None
    }

    fn mute(&self) -> Option<Mute> {
        None
    }

    /// Gets ready to play `format`, one of `formats`, muted if the device can
    /// mute, and returns once outputs can be turned on without noise. Called
    /// again without `close` to change the format, which drops what was not
    /// played yet.
    fn open(&self, format: &Format) -> impl Future<Output = Result<()>> + Send;

    /// Stops at once. Also called after an `open` that failed or was dropped.
    fn close(&self) -> impl Future<Output = Result<()>> + Send;

    /// Takes whole frames of `data`, which is not empty, at least one, and
    /// returns how many bytes. Only one future writes at a time. What was taken
    /// is played also if nothing follows, and silence after it.
    fn poll_write(&self, cx: &mut Context<'_>, data: &[u8]) -> Poll<Result<usize>>;

    /// Returns once all that was written has been played. Not during a write.
    fn drain(&self) -> impl Future<Output = Result<()>> + Send;

    /// How many frames were written and not played yet.
    fn queued(&self) -> usize;

    /// A step within the range of `gain`. Returns without waiting for a fade,
    /// and may be called again during one.
    fn set_gain(&self, db: f32) -> impl Future<Output = Result<()>> + Send {
        let _ = db;
        async { Err(Error::Unsupported) }
    }

    /// With `true`, returns once the device is silent.
    fn set_mute(&self, muted: bool) -> impl Future<Output = Result<()>> + Send {
        let _ = muted;
        async { Err(Error::Unsupported) }
    }
}

type Operation<'a> = Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>>;

pub trait DynDriver: Send + Sync {
    fn info(&self) -> &Info;

    fn as_any(&self) -> &dyn Any;

    fn jack(&self) -> &Jack;

    fn run(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>>;

    fn open<'a>(&'a self, format: &'a Format) -> Operation<'a>;

    fn close(&self) -> Operation<'_>;

    fn poll_write(&self, cx: &mut Context<'_>, data: &[u8]) -> Poll<Result<usize>>;

    fn drain(&self) -> Operation<'_>;

    fn queued(&self) -> usize;

    fn set_outputs(&self, on: Outputs) -> Operation<'_>;

    fn set_gain(&self, db: f32) -> Operation<'_>;

    fn set_mute(&self, muted: bool) -> Operation<'_>;
}

struct Bound<D, R> {
    driver: D,
    routing: R,
    info: Info,
    jack: Jack,
}

impl<D: Driver, R: OutputRouting> DynDriver for Bound<D, R> {
    fn info(&self) -> &Info {
        &self.info
    }

    fn as_any(&self) -> &dyn Any {
        &self.driver
    }

    fn jack(&self) -> &Jack {
        &self.jack
    }

    fn run(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(self.routing.run(&self.jack))
    }

    fn open<'a>(&'a self, format: &'a Format) -> Operation<'a> {
        Box::pin(self.driver.open(format))
    }

    fn close(&self) -> Operation<'_> {
        Box::pin(self.driver.close())
    }

    fn poll_write(&self, cx: &mut Context<'_>, data: &[u8]) -> Poll<Result<usize>> {
        self.driver.poll_write(cx, data)
    }

    fn drain(&self) -> Operation<'_> {
        Box::pin(self.driver.drain())
    }

    fn queued(&self) -> usize {
        self.driver.queued()
    }

    fn set_outputs(&self, on: Outputs) -> Operation<'_> {
        Box::pin(self.routing.set(on))
    }

    fn set_gain(&self, db: f32) -> Operation<'_> {
        Box::pin(self.driver.set_gain(db))
    }

    fn set_mute(&self, muted: bool) -> Operation<'_> {
        Box::pin(self.driver.set_mute(muted))
    }
}

/// What a routing reports connections through, given to its `run`.
pub struct Jack {
    device: OnceLock<DeviceId>,
    detectable: Outputs,
    wish: Spinlock<Wish>,
    changed: Signal<()>,
    hardware: Mutex<Hardware>,
    /// Held during a write or a drain, whose waker `waiting` is.
    writing: Mutex<()>,
    waiting: Spinlock<Option<Waker>>,
}

/// What the hardware is to be brought to.
struct Wish {
    connected: Outputs,
    /// Those that `connected` tells of.
    known: Outputs,
    selection: Selection,
    /// There is a `Stream`.
    open: bool,
    muted: bool,
    quiet: bool,
}

/// What the hardware is known to be at: `None` while it is not.
struct Hardware {
    open: bool,
    on: Option<Outputs>,
    muted: Option<bool>,
}

impl Jack {
    fn new(detectable: Outputs) -> Self {
        Self {
            device: OnceLock::new(),
            detectable,
            wish: Spinlock::new(Wish {
                connected: Outputs::empty(),
                known: Outputs::empty(),
                selection: Selection::Auto,
                open: false,
                muted: false,
                quiet: false,
            }),
            changed: Signal::new(),
            hardware: Mutex::new(Hardware { open: false, on: None, muted: None }),
            writing: Mutex::new(()),
            waiting: Spinlock::new(None),
        }
    }

    /// Whether `outputs`, of the `detectable` ones, are connected. The same as
    /// before is ignored. The events are out before this returns.
    pub fn report(&self, outputs: Outputs, connected: bool) {
        let outputs = outputs & self.detectable;
        let changed = self.wish.with(|wish| {
            let before = (wish.connected, wish.known);
            wish.connected.set(outputs, connected);
            wish.known |= outputs;
            before != (wish.connected, wish.known)
        });
        if !changed {
            return;
        }
        if let Some(&device) = self.device.get() {
            registry::report(device, |tell| tell(0, self.connected().contains(Outputs::HEADPHONE)));
        }
        self.changed.signal(());
    }

    fn connected(&self) -> Outputs {
        self.wish.with(|wish| wish.connected)
    }
}

pub enum AudioClass {}

impl DeviceClass for AudioClass {
    type Dyn = dyn DynDriver;
    type Info<'a> = &'a Info;

    const CONNECTIONS: &'static [(Event, Event)] = &[(Event::HeadphoneInserted, Event::HeadphoneRemoved)];

    fn info(driver: &Self::Dyn) -> &Info {
        driver.info()
    }

    fn as_any(driver: &Self::Dyn) -> &dyn Any {
        driver.as_any()
    }

    fn removed(driver: &Self::Dyn) {
        if let Some(waker) = driver.jack().waiting.with(Option::take) {
            waker.wake();
        }
    }
}

impl<D: Driver, R: OutputRouting> Cast<Bound<D, R>> for AudioClass {
    fn cast(entry: Arc<Entry<Self, Bound<D, R>>>) -> Arc<Entry<Self, Self::Dyn>> {
        entry
    }

    fn run(entry: Arc<Entry<Self, Self::Dyn>>) -> Task {
        Box::pin(async move {
            let driver = &entry.driver;
            join!(driver.run(), follow(driver), give_up_detecting(driver.jack()));
        })
    }
}

async fn give_up_detecting(jack: &Jack) {
    if jack.detectable.is_empty() {
        return;
    }
    sleep(DETECT_TIMEOUT).await;
    let unknown = jack.detectable - jack.wish.with(|wish| wish.known);
    if !unknown.is_empty() {
        crate::error!("audio: {unknown:?} not detected, taken as not connected");
        jack.report(unknown, false);
    }
}

/// Brings the hardware to what is wished, for what does not wait for it.
async fn follow(driver: &dyn DynDriver) {
    let jack = driver.jack();
    let mut failed = false;
    loop {
        if failed {
            let _ = timeout(RETRY, jack.changed.wait_async()).await;
        } else {
            jack.changed.wait_async().await;
        }
        let mut hardware = jack.hardware.lock_async().await;
        if !hardware.open {
            failed = false;
            continue;
        }
        let result = if jack.wish.with(|wish| wish.open) {
            route(driver, &mut hardware).await
        } else {
            shut(driver, &mut hardware).await
        };
        if let Err(error) = result
            && !failed
        {
            crate::error!("audio: switching the outputs: {error:?}");
        }
        failed = result.is_err();
    }
}

/// Those that play once the device is open, but for `always_on`.
fn wanted(info: &Info, wish: &Wish) -> Outputs {
    match wish.selection {
        Selection::Auto if !wish.connected.is_empty() => wish.connected,
        Selection::Auto => info.outputs - info.detectable,
        Selection::Fixed(outputs) => outputs,
    }
}

async fn route(driver: &dyn DynDriver, hardware: &mut Hardware) -> Result<()> {
    let info = driver.info();
    let on = driver.jack().wish.with(|wish| {
        let ready = !wish.quiet && wish.known.contains(info.detectable);
        if ready { wanted(info, wish) - info.always_on } else { Outputs::empty() }
    });
    set_outputs(driver, hardware, on).await
}

async fn set_outputs(driver: &dyn DynDriver, hardware: &mut Hardware, on: Outputs) -> Result<()> {
    if hardware.on != Some(on) {
        hardware.on = None;
        driver.set_outputs(on).await?;
        hardware.on = Some(on);
    }
    Ok(())
}

async fn mute(driver: &dyn DynDriver, hardware: &mut Hardware) -> Result<()> {
    let muted = driver.jack().wish.with(|wish| wish.muted || wish.quiet);
    set_mute(driver, hardware, muted).await
}

async fn set_mute(driver: &dyn DynDriver, hardware: &mut Hardware, muted: bool) -> Result<()> {
    if driver.info().mute.is_some() && hardware.muted != Some(muted) {
        hardware.muted = None;
        driver.set_mute(muted).await?;
        hardware.muted = Some(muted);
    }
    Ok(())
}

async fn start(driver: &dyn DynDriver, hardware: &mut Hardware, config: &StreamConfig) -> Result<()> {
    let info = driver.info();
    if hardware.open {
        set_mute(driver, hardware, true).await?;
    }
    hardware.open = true;
    hardware.muted = None;
    driver.open(&config.format).await?;
    hardware.muted = Some(true);
    if info.gain.is_some() {
        driver.set_gain(config.gain_db).await?;
    }
    route(driver, hardware).await?;
    driver.jack().wish.with(|wish| wish.muted = config.muted);
    mute(driver, hardware).await
}

async fn shut(driver: &dyn DynDriver, hardware: &mut Hardware) -> Result<()> {
    let muted = set_mute(driver, hardware, true).await;
    let off = set_outputs(driver, hardware, Outputs::empty()).await;
    driver.close().await?;
    hardware.open = false;
    muted.and(off)
}

pub type AudioDevice = Device<AudioClass>;

impl AudioDevice {
    /// `InvalidArgument` if `routing` has no outputs or tells of ones it does
    /// not have, or `driver` has a gain without a range or steps.
    pub fn register<D: Driver, R: OutputRouting>(driver: D, routing: R) -> Result<Self> {
        let OutputRoutingInfo { outputs, detectable, always_on } = R::INFO;
        let (formats, gain, mute) = (driver.formats(), driver.gain(), driver.mute());
        let info = Info { formats, outputs, detectable, always_on, gain, mute };
        info.check()?;
        let jack = Jack::new(detectable);
        Ok(registry::register(Bound { driver, routing, info, jack }, |device: &Self| {
            let _ = device.jack().device.set(device.id());
        }))
    }

    /// Those that are known to be connected.
    pub fn connected(&self) -> Outputs {
        self.jack().connected()
    }

    /// Those that are heard while a stream plays. May have more than was
    /// selected, as some cannot be turned off.
    pub fn active(&self) -> Outputs {
        let info = self.info();
        self.jack().wish.with(|wish| (wanted(info, wish) | info.always_on) - (info.detectable - wish.connected))
    }

    pub fn selection(&self) -> Selection {
        self.jack().wish.with(|wish| wish.selection)
    }

    /// Also while a stream plays, or none is open. `Unsupported` for outputs
    /// that the device does not have. After another error, it is tried again.
    pub async fn select(&self, selection: Selection) -> Result<()> {
        let driver = self.live()?;
        if let Selection::Fixed(outputs) = selection
            && !self.info().outputs.contains(outputs)
        {
            return Err(Error::Unsupported);
        }
        let jack = self.jack();
        jack.wish.with(|wish| wish.selection = selection);
        // Should this be dropped.
        jack.changed.signal(());
        let mut hardware = jack.hardware.lock_async().await;
        if hardware.open { route(driver, &mut hardware).await } else { Ok(()) }
    }

    /// `InUse` while there is another stream, `Unsupported` for a format, a
    /// gain or a mute that the device does not have, and `InvalidArgument` for
    /// a gain out of its range.
    pub async fn open(&self, config: &StreamConfig) -> Result<Stream> {
        self.live()?;
        let config = self.check(config)?;
        if self.jack().wish.with(|wish| core::mem::replace(&mut wish.open, true)) {
            return Err(Error::InUse);
        }
        Stream { device: self.clone(), format: config.format }.start(&config).await
    }

    /// Mutes the device and turns its outputs off, whoever has it open, until
    /// `resume`. Returns once it is silent, for the power to go.
    pub async fn quiesce(&self) -> Result<()> {
        self.set_quiet(true).await
    }

    pub async fn resume(&self) -> Result<()> {
        self.set_quiet(false).await
    }

    async fn set_quiet(&self, quiet: bool) -> Result<()> {
        let driver = self.live()?;
        let jack = self.jack();
        jack.wish.with(|wish| wish.quiet = quiet);
        let mut hardware = jack.hardware.lock_async().await;
        if !hardware.open {
            return Ok(());
        }
        if quiet {
            let muted = mute(driver, &mut hardware).await;
            muted.and(route(driver, &mut hardware).await)
        } else {
            route(driver, &mut hardware).await?;
            mute(driver, &mut hardware).await
        }
    }

    fn check(&self, config: &StreamConfig) -> Result<StreamConfig> {
        let info = self.info();
        if !info.supports(&config.format) || (config.muted && info.mute.is_none()) {
            return Err(Error::Unsupported);
        }
        let gain_db = if info.gain.is_none() && config.gain_db == 0.0 { 0.0 } else { self.step(config.gain_db)? };
        Ok(StreamConfig { gain_db, ..*config })
    }

    /// The step of the gain next to `db`.
    fn step(&self, db: f32) -> Result<f32> {
        let gain = self.info().gain.ok_or(Error::Unsupported)?;
        if !(gain.min_db..=gain.max_db).contains(&db) {
            return Err(Error::InvalidArgument);
        }
        Ok((gain.min_db + round((db - gain.min_db) / gain.step_db) * gain.step_db).min(gain.max_db))
    }

    fn jack(&self) -> &Jack {
        self.driver().jack()
    }
}

/// Plays what is written, until dropped or closed. Its operations may run at
/// the same time as a write, and return `Removed` once the device is.
pub struct Stream {
    device: AudioDevice,
    format: Format,
}

impl Stream {
    async fn start(mut self, config: &StreamConfig) -> Result<Self> {
        self.format = config.format;
        let driver = self.device.live()?;
        let mut hardware = driver.jack().hardware.lock_async().await;
        let result = start(driver, &mut hardware, config).await;
        if result.is_err() {
            let _ = shut(driver, &mut hardware).await;
        }
        drop(hardware);
        result.map(|()| self)
    }

    pub fn device(&self) -> &AudioDevice {
        &self.device
    }

    pub fn format(&self) -> Format {
        self.format
    }

    /// Changes the format, without turning the outputs off. What was not
    /// played yet is dropped. If it fails, the stream is closed.
    pub async fn reopen(self, config: &StreamConfig) -> Result<Self> {
        let config = self.device.check(config)?;
        self.start(&config).await
    }

    /// Stops at once, and returns once the device is closed. Dropping the
    /// stream does the same without waiting.
    pub async fn close(self) -> Result<()> {
        let driver = self.device.live()?;
        let mut hardware = driver.jack().hardware.lock_async().await;
        shut(driver, &mut hardware).await
    }

    /// Blocks while the device is full, so not to be called on the thread of
    /// the drivers.
    pub fn write(&self, data: &[u8]) -> Result<()> {
        block_on(self.write_async(data))
    }

    /// Returns once all of `data`, whole frames, was taken, not played. If it
    /// is dropped, some was. Writes run one at a time.
    pub async fn write_async(&self, data: &[u8]) -> Result<()> {
        if !data.len().is_multiple_of(self.format.frame_bytes()) {
            return Err(Error::InvalidArgument);
        }
        let driver = self.device.driver();
        let _writing = driver.jack().writing.lock_async().await;
        let mut rest = data;
        while !rest.is_empty() {
            let taken = self.while_live(|cx| driver.poll_write(cx, rest)).await?;
            rest = &rest[taken..];
        }
        Ok(())
    }

    /// Returns once all that was written has been played.
    pub async fn drain(&self) -> Result<()> {
        let driver = self.device.driver();
        let _writing = driver.jack().writing.lock_async().await;
        let mut drain = driver.drain();
        self.while_live(|cx| drain.as_mut().poll(cx)).await
    }

    /// How many frames were written and not played yet.
    pub fn queued(&self) -> usize {
        self.device.driver().queued()
    }

    /// Takes the nearest step. `InvalidArgument` out of the range of the
    /// device's `gain`, and `Unsupported` without one.
    pub async fn set_gain(&self, db: f32) -> Result<()> {
        let driver = self.device.live()?;
        let db = self.device.step(db)?;
        let _hardware = driver.jack().hardware.lock_async().await;
        driver.set_gain(db).await
    }

    /// With `true`, returns once the device is silent. `Unsupported` without a
    /// `mute`.
    pub async fn set_mute(&self, muted: bool) -> Result<()> {
        let driver = self.device.live()?;
        if driver.info().mute.is_none() {
            return Err(Error::Unsupported);
        }
        let jack = driver.jack();
        let mut hardware = jack.hardware.lock_async().await;
        jack.wish.with(|wish| wish.muted = muted);
        mute(driver, &mut hardware).await
    }

    /// Only with `writing` locked.
    async fn while_live<T>(&self, mut poll: impl FnMut(&mut Context<'_>) -> Poll<Result<T>>) -> Result<T> {
        let waiting = &self.device.jack().waiting;
        poll_fn(|cx| {
            let waker = cx.waker().clone();
            // What it replaces is dropped outside the critical section.
            let _old = waiting.with(|waiting| waiting.replace(waker));
            if self.device.is_removed() { Poll::Ready(Err(Error::Removed)) } else { poll(cx) }
        })
        .await
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        let jack = self.device.jack();
        jack.wish.with(|wish| wish.open = false);
        jack.changed.signal(());
    }
}

/// Before the power goes: quiets all devices, for as long as `limit`.
pub(super) async fn quiesce_all(limit: Duration) {
    let quiesce = async {
        for device in AudioDevice::find(|_| true) {
            if let Err(error) = device.quiesce().await {
                crate::error!("audio: quieting a device: {error:?}");
            }
        }
    };
    if timeout(limit, quiesce).await.is_err() {
        crate::error!("audio: the devices did not get quiet");
    }
}

#[cfg(test)]
mod tests;

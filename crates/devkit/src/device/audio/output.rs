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
use core::pin::Pin;
use core::task::{Context, Poll, Waker};

use super::{Format, FormatRange, Gain, Operation, RETRY};
use crate::device::registry::{self, Cast, Entry, Task};
use crate::device::{Device, DeviceClass, DeviceId, Error, Event, Result};
use crate::executor::{block_on, join, sleep, timeout};
use crate::sync::{Mutex, OnceLock, Signal, Spinlock};
use crate::time::Duration;

mod detect;

pub use detect::{PinDetect, Polled, Waited};

/// How long the outputs wait for a routing to tell what is connected.
const DETECT_TIMEOUT: Duration = Duration::from_secs(1);

crate::bitflags! {
    /// What the sound of a device comes out of.
    pub struct Outputs: u8 {
        const SPEAKER = 1 << 0;
        const HEADPHONE = 1 << 1;
    }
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
        if outputs && self.gain.is_none_or(|gain| gain.is_valid()) { Ok(()) } else { Err(Error::InvalidArgument) }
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
    /// played yet. `InUse` while something else has the clocks at another rate.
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

    /// The rate that the clocks run at now, for this device or others that
    /// share them, if they are shared.
    fn clock_rate(&self) -> Option<u32> {
        None
    }
}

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

    fn clock_rate(&self) -> Option<u32>;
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

    fn clock_rate(&self) -> Option<u32> {
        self.driver.clock_rate()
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
    taken: bool,
    /// It has started.
    running: bool,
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
                taken: false,
                running: false,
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

    fn is_running(&self) -> bool {
        self.wish.with(|wish| wish.running)
    }

    fn halt(&self) {
        self.wish.with(|wish| wish.running = false);
        self.wake();
    }

    fn wake(&self) {
        if let Some(waker) = self.waiting.with(Option::take) {
            waker.wake();
        }
    }
}

/// Has the hardware closed in the background when dropped.
struct Closing<'a>(&'a Jack);

impl Drop for Closing<'_> {
    fn drop(&mut self) {
        self.0.halt();
        self.0.changed.signal(());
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
        driver.jack().wake();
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
        let result = if jack.is_running() {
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

async fn open(driver: &dyn DynDriver, hardware: &mut Hardware, format: &Format, gain_db: Option<f32>) -> Result<()> {
    if hardware.open {
        set_mute(driver, hardware, true).await?;
    }
    hardware.open = true;
    hardware.muted = None;
    driver.open(format).await?;
    hardware.muted = Some(true);
    if let Some(db) = gain_db {
        driver.set_gain(db).await?;
    }
    route(driver, hardware).await?;
    mute(driver, hardware).await
}

async fn shut(driver: &dyn DynDriver, hardware: &mut Hardware) -> Result<()> {
    if !hardware.open {
        return Ok(());
    }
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

    /// The rate that the clocks run at now, for this device or others that
    /// share them, such as an input: the only one that can start meanwhile.
    pub fn clock_rate(&self) -> Option<u32> {
        self.driver().clock_rate()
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

    fn jack(&self) -> &Jack {
        self.driver().jack()
    }
}

/// The use of a device, by one at a time. Plays what is written while it runs,
/// from `start` to `stop`, any number of times. The hardware is off in between,
/// and the settings stay. Its operations may run at the same time as a write,
/// and return `Removed` once the device is.
pub struct Stream {
    device: AudioDevice,
    settings: Spinlock<Settings>,
}

#[derive(Clone, Copy)]
struct Settings {
    format: Format,
    /// `None` on a device without a gain.
    gain_db: Option<f32>,
}

impl Stream {
    /// Stopped, at 0 dB or what is next to that, and not muted. `InUse` while
    /// there is another one, `Unsupported` for a format that the device does
    /// not have.
    pub fn new(device: &AudioDevice, format: Format) -> Result<Self> {
        let driver = device.live()?;
        let info = driver.info();
        if !info.supports(&format) {
            return Err(Error::Unsupported);
        }
        let gain_db = info.gain.map(|gain| gain.step(0f32.clamp(gain.min_db, gain.max_db))).transpose()?;
        let taken = driver.jack().wish.with(|wish| {
            let taken = core::mem::replace(&mut wish.taken, true);
            if !taken {
                wish.muted = false;
            }
            taken
        });
        if taken {
            return Err(Error::InUse);
        }
        Ok(Self { device: device.clone(), settings: Spinlock::new(Settings { format, gain_db }) })
    }

    pub fn device(&self) -> &AudioDevice {
        &self.device
    }

    pub fn format(&self) -> Format {
        self.settings.with(|settings| settings.format)
    }

    /// Returns once writes are heard, and does nothing if it runs already.
    /// `InUse` while something else has the clocks at another rate, which
    /// `clock_rate` of the device tells.
    pub async fn start(&self) -> Result<()> {
        let driver = self.device.live()?;
        let mut hardware = driver.jack().hardware.lock_async().await;
        if driver.jack().is_running() { Ok(()) } else { self.run(driver, &mut hardware).await }
    }

    async fn run(&self, driver: &dyn DynDriver, hardware: &mut Hardware) -> Result<()> {
        let closing = Closing(driver.jack());
        let Settings { format, gain_db } = self.settings.with(|settings| *settings);
        let result = open(driver, hardware, &format, gain_db).await;
        if result.is_err() {
            let _ = shut(driver, hardware).await;
        } else {
            driver.jack().wish.with(|wish| wish.running = true);
            core::mem::forget(closing);
        }
        result
    }

    /// Stops at once, without what was not played yet, and returns once the
    /// hardware is off. Dropping the stream does the same without waiting.
    pub async fn stop(&self) -> Result<()> {
        let driver = self.device.live()?;
        let closing = Closing(driver.jack());
        driver.jack().halt();
        let mut hardware = driver.jack().hardware.lock_async().await;
        shut(driver, &mut hardware).await?;
        core::mem::forget(closing);
        Ok(())
    }

    /// While it runs, the outputs stay on, and what was not played yet is
    /// dropped; it stops if that fails. Waits for a write. `Unsupported` for a
    /// format that the device does not have, which changes nothing.
    pub async fn set_format(&self, format: Format) -> Result<()> {
        let driver = self.device.live()?;
        if !driver.info().supports(&format) {
            return Err(Error::Unsupported);
        }
        let _writing = driver.jack().writing.lock_async().await;
        let mut hardware = driver.jack().hardware.lock_async().await;
        self.settings.with(|settings| settings.format = format);
        if driver.jack().is_running() { self.run(driver, &mut hardware).await } else { Ok(()) }
    }

    /// Blocks while the device is full, so not to be called on the thread of
    /// the drivers.
    pub fn write(&self, data: &[u8]) -> Result<()> {
        block_on(self.write_async(data))
    }

    /// Returns once all of `data`, whole frames, was taken, not played. If it
    /// is dropped, some was. Writes run one at a time. `InvalidArgument` while
    /// it is stopped, also if that happens meanwhile, as from `drain`.
    pub async fn write_async(&self, data: &[u8]) -> Result<()> {
        let driver = self.device.driver();
        let _writing = driver.jack().writing.lock_async().await;
        if !data.len().is_multiple_of(self.format().frame_bytes()) {
            return Err(Error::InvalidArgument);
        }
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
        if self.device.jack().is_running() { self.device.driver().queued() } else { 0 }
    }

    /// Takes the nearest step. `InvalidArgument` out of the range of the
    /// device's `gain`, and `Unsupported` without one.
    pub async fn set_gain(&self, db: f32) -> Result<()> {
        let driver = self.device.live()?;
        let db = driver.info().gain.ok_or(Error::Unsupported)?.step(db)?;
        let _hardware = driver.jack().hardware.lock_async().await;
        self.settings.with(|settings| settings.gain_db = Some(db));
        if driver.jack().is_running() { driver.set_gain(db).await } else { Ok(()) }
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
        if jack.is_running() { mute(driver, &mut hardware).await } else { Ok(()) }
    }

    /// Only with `writing` locked.
    async fn while_live<T>(&self, mut poll: impl FnMut(&mut Context<'_>) -> Poll<Result<T>>) -> Result<T> {
        let jack = self.device.jack();
        poll_fn(|cx| {
            let waker = cx.waker().clone();
            // What it replaces is dropped outside the critical section.
            let _old = jack.waiting.with(|waiting| waiting.replace(waker));
            if self.device.is_removed() {
                Poll::Ready(Err(Error::Removed))
            } else if !jack.is_running() {
                Poll::Ready(Err(Error::InvalidArgument))
            } else {
                poll(cx)
            }
        })
        .await
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        let closing = Closing(self.device.jack());
        drop(closing);
        self.device.jack().wish.with(|wish| wish.taken = false);
    }
}

/// Before the power goes: quiets all devices, for as long as `limit`.
pub(in crate::device) async fn quiesce_all(limit: Duration) {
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

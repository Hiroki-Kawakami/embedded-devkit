/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Audio inputs that record PCM, with the microphones behind them.
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use core::any::Any;
use core::future::{Future, poll_fn};
use core::task::{Context, Poll, Waker};

use super::{Format, FormatRange, Gain, Operation, RETRY, Sample};
use crate::device::registry::{self, Cast, Entry, Task};
use crate::device::{Device, DeviceClass, Error, Result};
use crate::executor::{block_on, timeout};
use crate::sync::{Mutex, Signal, Spinlock};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SourceType {
    /// One built in.
    Microphone,
    /// That of a headset in the jack, whether there is one or not.
    Headset,
    /// What the device plays, in step with the others, for the cancellation of
    /// echoes. Its gain is fixed.
    Reference,
}

/// One channel that can be recorded.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Source {
    pub kind: SourceType,
    /// Of those of its kind, from 0. Of two, 0 is the left one.
    pub channel: u8,
}

impl Source {
    /// The only one, or the left one of two.
    pub const MICROPHONE: Self = Self::new(SourceType::Microphone, 0);
    /// The same as `MICROPHONE`.
    pub const MICROPHONE_LEFT: Self = Self::MICROPHONE;
    pub const MICROPHONE_RIGHT: Self = Self::new(SourceType::Microphone, 1);
    pub const HEADSET: Self = Self::new(SourceType::Headset, 0);
    pub const REFERENCE: Self = Self::new(SourceType::Reference, 0);

    pub const fn new(kind: SourceType, channel: u8) -> Self {
        Self { kind, channel }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct InputInfo {
    /// Sets of sources that can be recorded at once, each also in part and in
    /// any order.
    pub modes: &'static [&'static [Source]],
    pub formats: FormatRange,
    gain: Option<Gain>,
}

impl InputInfo {
    /// `None` if there is no such source, or its gain is fixed.
    pub fn gain(&self, source: Source) -> Option<Gain> {
        let exists = self.modes.iter().any(|mode| mode.contains(&source));
        self.gain.filter(|_| exists && source.kind != SourceType::Reference)
    }

    pub fn supports(&self, config: &InputConfig<'_>) -> bool {
        let sources = config.sources;
        self.formats.contains(&config.format())
            && self.modes.iter().any(|mode| sources.iter().all(|source| mode.contains(source)))
    }

    fn check(&self) -> Result<()> {
        let modes = !self.modes.is_empty() && self.modes.iter().all(|mode| !mode.is_empty() && are_distinct(mode));
        if modes && self.gain.is_none_or(|gain| gain.is_valid()) { Ok(()) } else { Err(Error::InvalidArgument) }
    }
}

fn are_distinct(sources: &[Source]) -> bool {
    sources.iter().enumerate().all(|(n, source)| !sources[..n].contains(source))
}

/// What is recorded.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct InputConfig<'a> {
    pub rate: u32,
    pub sample: Sample,
    /// One for each channel, in order.
    pub sources: &'a [Source],
}

impl InputConfig<'_> {
    /// What is read. Of more sources than any device has, it has no channels.
    pub const fn format(&self) -> Format {
        let channels = if self.sources.len() <= Inputs::MAX { self.sources.len() as u8 } else { 0 };
        Format { rate: self.rate, sample: self.sample, channels }
    }
}

/// One of a driver's inputs, by its number there.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub struct Input {
    pub number: u8,
    pub gain_db: f32,
}

/// The inputs that are recorded, in the order of the channels.
#[derive(Default)]
pub struct Inputs {
    list: [Input; Self::MAX],
    /// Counts also those that `list` had no room for.
    len: usize,
}

impl Inputs {
    pub const MAX: usize = 8;

    /// The stream may have set another gain than `initial_gain_db`.
    pub fn add(&mut self, number: u8, initial_gain_db: f32) {
        if let Some(slot) = self.list.get_mut(self.len) {
            *slot = Input { number, gain_db: initial_gain_db };
        }
        self.len += 1;
    }

    pub fn as_slice(&self) -> &[Input] {
        &self.list[..self.len.min(Self::MAX)]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct InputRoutingInfo {
    /// See `InputInfo`.
    pub modes: &'static [&'static [Source]],
}

/// What is at the inputs of a driver, which only a board knows. Its futures are
/// called one at a time, and in turn with the driver.
pub trait InputRouting: Send + Sync + 'static {
    const INFO: InputRoutingInfo;

    /// Adds an input for each source of `config`, which are of one mode, in
    /// their order, and turns on what they need.
    fn open(&self, config: &InputConfig<'_>, inputs: &mut Inputs) -> impl Future<Output = Result<()>> + Send;

    /// Also called after an `open` that failed or was dropped.
    fn close(&self) -> impl Future<Output = Result<()>> + Send {
        async { Ok(()) }
    }
}

/// Its futures are called one at a time. They may be dropped before they
/// finish; `close` then undoes what they did.
pub trait InputDriver: Send + Sync + 'static {
    /// The channels are how many inputs can be recorded at once. Asked for
    /// once, as the device is registered, as is `gain`.
    fn formats(&self) -> FormatRange;

    fn gain(&self) -> Option<Gain> {
        None
    }

    /// Starts to record `inputs`, one for each channel of `format`, which is one
    /// of `formats`. Returns once what they record is free of noise from
    /// starting. `InUse` while something else has the clocks at another rate.
    fn open(&self, format: &Format, inputs: &Inputs) -> impl Future<Output = Result<()>> + Send;

    /// Also called after an `open` that failed or was dropped.
    fn close(&self) -> impl Future<Output = Result<()>> + Send;

    /// Fills `data`, which has room for whole frames, with at least one, and
    /// returns how many bytes. Only one future reads at a time.
    fn poll_read(&self, cx: &mut Context<'_>, data: &mut [u8]) -> Poll<Result<usize>>;

    /// How many frames were dropped since `open`, as nothing read them in time.
    fn lost(&self) -> u64;

    /// A step within the range of `gain`, for the input of `channel`, while it
    /// is open.
    fn set_gain(&self, channel: u8, db: f32) -> impl Future<Output = Result<()>> + Send {
        let _ = (channel, db);
        async { Err(Error::Unsupported) }
    }

    /// As that of `Driver`.
    fn clock_rate(&self) -> Option<u32> {
        None
    }
}

/// Those that a stream has set, by the channel.
type Gains = [Option<f32>; Inputs::MAX];

pub trait DynInputDriver: Send + Sync {
    fn info(&self) -> &InputInfo;

    fn as_any(&self) -> &dyn Any;

    fn recorder(&self) -> &Recorder;

    fn open<'a>(&'a self, config: &'a InputConfig<'a>, gains: &'a Gains) -> Operation<'a>;

    fn close(&self) -> Operation<'_>;

    fn poll_read(&self, cx: &mut Context<'_>, data: &mut [u8]) -> Poll<Result<usize>>;

    fn lost(&self) -> u64;

    fn set_gain(&self, channel: u8, db: f32) -> Operation<'_>;

    fn clock_rate(&self) -> Option<u32>;
}

struct Bound<D, R> {
    driver: D,
    routing: R,
    info: InputInfo,
    recorder: Recorder,
}

impl<D: InputDriver, R: InputRouting> DynInputDriver for Bound<D, R> {
    fn info(&self) -> &InputInfo {
        &self.info
    }

    fn as_any(&self) -> &dyn Any {
        &self.driver
    }

    fn recorder(&self) -> &Recorder {
        &self.recorder
    }

    fn open<'a>(&'a self, config: &'a InputConfig<'a>, gains: &'a Gains) -> Operation<'a> {
        Box::pin(async move {
            let mut inputs = Inputs::default();
            self.routing.open(config, &mut inputs).await?;
            if inputs.len != config.sources.len() {
                return Err(Error::InvalidArgument);
            }
            for (input, gain) in inputs.list.iter_mut().zip(gains) {
                input.gain_db = gain.unwrap_or(input.gain_db);
            }
            self.driver.open(&config.format(), &inputs).await
        })
    }

    fn close(&self) -> Operation<'_> {
        Box::pin(async {
            let closed = self.driver.close().await;
            closed.and(self.routing.close().await)
        })
    }

    fn poll_read(&self, cx: &mut Context<'_>, data: &mut [u8]) -> Poll<Result<usize>> {
        self.driver.poll_read(cx, data)
    }

    fn lost(&self) -> u64 {
        self.driver.lost()
    }

    fn set_gain(&self, channel: u8, db: f32) -> Operation<'_> {
        Box::pin(self.driver.set_gain(channel, db))
    }

    fn clock_rate(&self) -> Option<u32> {
        self.driver.clock_rate()
    }
}

/// The state of a device.
pub struct Recorder {
    /// There is an `InputStream`.
    taken: Spinlock<bool>,
    /// It has started.
    running: Spinlock<bool>,
    changed: Signal<()>,
    /// Whether the hardware is open.
    hardware: Mutex<bool>,
    /// Held during a read, whose waker `waiting` is.
    reading: Mutex<()>,
    waiting: Spinlock<Option<Waker>>,
}

impl Recorder {
    fn new() -> Self {
        Self {
            taken: Spinlock::new(false),
            running: Spinlock::new(false),
            changed: Signal::new(),
            hardware: Mutex::new(false),
            reading: Mutex::new(()),
            waiting: Spinlock::new(None),
        }
    }

    fn is_running(&self) -> bool {
        self.running.with(|running| *running)
    }

    fn halt(&self) {
        self.running.with(|running| *running = false);
        self.wake();
    }

    fn wake(&self) {
        if let Some(waker) = self.waiting.with(Option::take) {
            waker.wake();
        }
    }
}

/// Has the hardware closed in the background when dropped.
struct Closing<'a>(&'a Recorder);

impl Drop for Closing<'_> {
    fn drop(&mut self) {
        self.0.halt();
        self.0.changed.signal(());
    }
}

pub enum AudioInputClass {}

impl DeviceClass for AudioInputClass {
    type Dyn = dyn DynInputDriver;
    type Info<'a> = &'a InputInfo;

    fn info(driver: &Self::Dyn) -> &InputInfo {
        driver.info()
    }

    fn as_any(driver: &Self::Dyn) -> &dyn Any {
        driver.as_any()
    }

    fn removed(driver: &Self::Dyn) {
        driver.recorder().wake();
    }
}

impl<D: InputDriver, R: InputRouting> Cast<Bound<D, R>> for AudioInputClass {
    fn cast(entry: Arc<Entry<Self, Bound<D, R>>>) -> Arc<Entry<Self, Self::Dyn>> {
        entry
    }

    fn run(entry: Arc<Entry<Self, Self::Dyn>>) -> Task {
        Box::pin(async move { close_stopped(&entry.driver).await })
    }
}

/// Closes the hardware after streams that did not wait for it.
async fn close_stopped(driver: &dyn DynInputDriver) {
    let recorder = driver.recorder();
    let mut failed = false;
    loop {
        if failed {
            let _ = timeout(RETRY, recorder.changed.wait_async()).await;
        } else {
            recorder.changed.wait_async().await;
        }
        let mut open = recorder.hardware.lock_async().await;
        let result = if recorder.is_running() { Ok(()) } else { shut(driver, &mut open).await };
        if let Err(error) = result
            && !failed
        {
            crate::error!("audio input: closing: {error:?}");
        }
        failed = result.is_err();
    }
}

async fn shut(driver: &dyn DynInputDriver, open: &mut bool) -> Result<()> {
    if *open {
        driver.close().await?;
        *open = false;
    }
    Ok(())
}

pub type AudioInput = Device<AudioInputClass>;

impl AudioInput {
    /// `InvalidArgument` if `routing` has no modes, or one without sources or
    /// with the same twice, or `driver` has a gain without a range or steps.
    pub fn register<D: InputDriver, R: InputRouting>(driver: D, routing: R) -> Result<Self> {
        let info = InputInfo { modes: R::INFO.modes, formats: driver.formats(), gain: driver.gain() };
        info.check()?;
        Ok(registry::register(Bound { driver, routing, info, recorder: Recorder::new() }, |_: &Self| {}))
    }

    /// As that of an `AudioDevice`.
    pub fn clock_rate(&self) -> Option<u32> {
        self.driver().clock_rate()
    }
}

/// The use of an input, by one at a time. Records while it runs, from `start`
/// to `stop`, any number of times. The hardware is off in between, and the gains
/// stay. Its operations may run at the same time as a read, and return `Removed`
/// once the device is.
pub struct InputStream {
    device: AudioInput,
    format: Format,
    /// As many as `format` has channels.
    sources: [Source; Inputs::MAX],
    gains: Spinlock<Gains>,
}

impl InputStream {
    /// Stopped. `InUse` while there is another one, `Unsupported` for a format or
    /// sources that the device does not have, or not at once, and
    /// `InvalidArgument` for the same source twice.
    pub fn new(device: &AudioInput, config: &InputConfig<'_>) -> Result<Self> {
        let driver = device.live()?;
        if !are_distinct(config.sources) {
            return Err(Error::InvalidArgument);
        }
        if !driver.info().supports(config) {
            return Err(Error::Unsupported);
        }
        if driver.recorder().taken.with(|taken| core::mem::replace(taken, true)) {
            return Err(Error::InUse);
        }
        let mut sources = [Source::MICROPHONE; Inputs::MAX];
        sources[..config.sources.len()].copy_from_slice(config.sources);
        let gains = Spinlock::new([None; Inputs::MAX]);
        Ok(Self { device: device.clone(), format: config.format(), sources, gains })
    }

    pub fn device(&self) -> &AudioInput {
        &self.device
    }

    pub fn format(&self) -> Format {
        self.format
    }

    /// That of each channel.
    pub fn sources(&self) -> &[Source] {
        &self.sources[..usize::from(self.format.channels)]
    }

    /// Returns once what is recorded is free of noise from starting, and does
    /// nothing if it runs already. `InUse` while something else has the clocks at
    /// another rate, which `clock_rate` of the device tells.
    pub async fn start(&self) -> Result<()> {
        let driver = self.device.live()?;
        let recorder = driver.recorder();
        let mut open = recorder.hardware.lock_async().await;
        if recorder.is_running() {
            return Ok(());
        }
        let closing = Closing(recorder);
        shut(driver, &mut open).await?;
        *open = true;
        let config = InputConfig { rate: self.format.rate, sample: self.format.sample, sources: self.sources() };
        let gains = self.gains.with(|gains| *gains);
        let result = driver.open(&config, &gains).await;
        if result.is_err() {
            let _ = shut(driver, &mut open).await;
        } else {
            recorder.running.with(|running| *running = true);
            core::mem::forget(closing);
        }
        result
    }

    /// Drops what was not read yet, and returns once the hardware is off.
    /// Dropping the stream does the same without waiting.
    pub async fn stop(&self) -> Result<()> {
        let driver = self.device.live()?;
        let recorder = driver.recorder();
        let closing = Closing(recorder);
        recorder.halt();
        let mut open = recorder.hardware.lock_async().await;
        shut(driver, &mut open).await?;
        core::mem::forget(closing);
        Ok(())
    }

    /// Blocks until `data` is full, so not to be called on the thread of the
    /// drivers.
    pub fn read(&self, data: &mut [u8]) -> Result<()> {
        block_on(self.read_async(data))
    }

    /// Returns once `data`, which has room for whole frames, is full. If it is
    /// dropped, what it has read is gone. Reads run one at a time.
    /// `InvalidArgument` while it is stopped, also if that happens meanwhile.
    pub async fn read_async(&self, data: &mut [u8]) -> Result<()> {
        if !data.len().is_multiple_of(self.format.frame_bytes()) {
            return Err(Error::InvalidArgument);
        }
        let driver = self.device.driver();
        let recorder = driver.recorder();
        let _reading = recorder.reading.lock_async().await;
        let mut len = 0;
        while len < data.len() {
            len += poll_fn(|cx| {
                let waker = cx.waker().clone();
                // What it replaces is dropped outside the critical section.
                let _old = recorder.waiting.with(|waiting| waiting.replace(waker));
                if self.device.is_removed() {
                    Poll::Ready(Err(Error::Removed))
                } else if !recorder.is_running() {
                    Poll::Ready(Err(Error::InvalidArgument))
                } else {
                    driver.poll_read(cx, &mut data[len..])
                }
            })
            .await?;
        }
        Ok(())
    }

    /// How many frames were dropped since `start`, the oldest first, as they
    /// were not read in time.
    pub fn lost(&self) -> u64 {
        let driver = self.device.driver();
        if driver.recorder().is_running() { driver.lost() } else { 0 }
    }

    /// Takes the nearest step. A source starts with the gain that the board has
    /// for it. `Unsupported` for one whose gain is fixed, and `InvalidArgument`
    /// for one that is not recorded, or out of the range.
    pub async fn set_gain(&self, source: Source, db: f32) -> Result<()> {
        let driver = self.device.live()?;
        let channel = self.sources().iter().position(|&other| other == source).ok_or(Error::InvalidArgument)?;
        let db = driver.info().gain(source).ok_or(Error::Unsupported)?.step(db)?;
        let recorder = driver.recorder();
        let _hardware = recorder.hardware.lock_async().await;
        self.gains.with(|gains| gains[channel] = Some(db));
        if recorder.is_running() { driver.set_gain(channel as u8, db).await } else { Ok(()) }
    }
}

impl Drop for InputStream {
    fn drop(&mut self) {
        let recorder = self.device.driver().recorder();
        drop(Closing(recorder));
        recorder.taken.with(|taken| *taken = false);
    }
}

#[cfg(test)]
mod tests;

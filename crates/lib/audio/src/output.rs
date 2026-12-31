/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use devkit::device::audio::{self, AudioDevice};
use devkit::device::{self, DeviceId};
use devkit::executor::{block_on, sleep_until};
use devkit::heap::{self, Caps};
use devkit::math::powf;
use devkit::sync::Mutex;
use devkit::time::{Duration, Instant};

use crate::convert::{self, PcmLayout};
use crate::eq::{Biquad, Eq, EqConfig, EqControl};
use crate::gain::{Gain, GainConfig, GainControl};
use crate::{Error, Format, Pcm, Result, Sample};

pub const VOLUME_MAX: u8 = 150;
/// The volume that leaves the PCM as it is.
pub const VOLUME_UNITY: u8 = 100;

const VOLUME_DB_SPAN: f32 = 40.0;
const VOLUME_BOOST_DB: f32 = 6.0;
const VOLUME_FADE_MS: u32 = 100;
const OPEN_FADE_MS: u32 = 50;
const CHUNK_FRAMES: usize = 256;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Filter {
    HighPass { hz: f32, q: f32 },
    LowPass { hz: f32, q: f32 },
    LowShelf { hz: f32, q: f32, db: f32 },
    HighShelf { hz: f32, q: f32, db: f32 },
    Peaking { hz: f32, q: f32, db: f32 },
}

impl Filter {
    /// `None` if it is at more than `rate` can have.
    fn biquad(self, rate: u32) -> Option<Biquad> {
        let (Self::HighPass { hz, .. }
        | Self::LowPass { hz, .. }
        | Self::LowShelf { hz, .. }
        | Self::HighShelf { hz, .. }
        | Self::Peaking { hz, .. }) = self;
        if hz * 2.0 >= rate as f32 {
            return None;
        }
        Some(match self {
            Self::HighPass { hz, q } => Biquad::highpass(rate, hz, q),
            Self::LowPass { hz, q } => Biquad::lowpass(rate, hz, q),
            Self::LowShelf { hz, q, db } => Biquad::low_shelf(rate, hz, q, db),
            Self::HighShelf { hz, q, db } => Biquad::high_shelf(rate, hz, q, db),
            Self::Peaking { hz, q, db } => Biquad::peaking(rate, hz, q, db),
        })
    }
}

/// What makes up for the speaker or the headphones in use, at any rate.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub struct Correction {
    pub filters: &'static [Filter],
    /// All channels play their average.
    pub mono: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum VolumeControl {
    /// Fades, and goes above `VOLUME_UNITY`. The gain of the device is at 0 dB.
    #[default]
    Software,
    /// The gain and the mute of the device, up to 0 dB.
    Hardware,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct OutputConfig {
    pub volume: VolumeControl,
    /// How long the device stays open, and silent, after a stream: another one
    /// of the same format starts within it without the device starting again.
    /// Ends early if an `Input` needs the clocks at another rate.
    pub close_delay: Duration,
}

struct Settings {
    config: OutputConfig,
    correction: Correction,
    eq_enabled: bool,
    volume: u8,
    muted: bool,
}

impl Settings {
    fn is_hardware(&self) -> bool {
        self.config.volume == VolumeControl::Hardware
    }

    fn is_silent(&self) -> bool {
        self.muted || self.volume == 0
    }

    fn gain(&self) -> f32 {
        if self.is_silent() { 0.0 } else { powf(10.0, volume_db(self.volume) / 20.0) }
    }
}

fn volume_db(volume: u8) -> f32 {
    let above = f32::from(volume) - f32::from(VOLUME_UNITY);
    if above <= 0.0 {
        above * (VOLUME_DB_SPAN / f32::from(VOLUME_UNITY))
    } else {
        above * (VOLUME_BOOST_DB / f32::from(VOLUME_MAX - VOLUME_UNITY))
    }
}

/// Of the device, each `None` if it does not have it.
#[derive(Clone, Copy)]
struct Level {
    gain_db: Option<f32>,
    muted: Option<bool>,
}

/// The stream of the device, with what it is known to be at.
struct Player {
    stream: Arc<audio::Stream>,
    level: Level,
}

impl Player {
    fn new(device: &AudioDevice, format: audio::Format) -> device::Result<Self> {
        let stream = Arc::new(audio::Stream::new(device, format)?);
        Ok(Self { stream, level: Level { gain_db: None, muted: None } })
    }

    async fn start(&self, format: audio::Format) -> device::Result<()> {
        if self.stream.format() != format {
            self.stream.set_format(format).await?;
        }
        self.stream.start().await
    }

    async fn apply(&mut self, level: Level) {
        if level.muted == Some(true) {
            self.set_mute(true).await;
        }
        if let Some(db) = level.gain_db {
            self.set_gain(db).await;
        }
        if level.muted == Some(false) {
            self.set_mute(false).await;
        }
    }

    async fn set_gain(&mut self, db: f32) {
        if self.level.gain_db == Some(db) {
            return;
        }
        self.level.gain_db = None;
        let result = self.stream.set_gain(db).await;
        self.level.gain_db = result.is_ok().then_some(db);
        report("gain", result);
    }

    async fn set_mute(&mut self, muted: bool) {
        if self.level.muted == Some(muted) {
            return;
        }
        self.level.muted = None;
        let result = self.stream.set_mute(muted).await;
        self.level.muted = result.is_ok().then_some(muted);
        report("mute", result);
    }
}

/// The device, while it runs for a stream or after one.
#[derive(Default)]
struct Hardware {
    player: Option<Player>,
    /// Counts the streams.
    epoch: u32,
    /// From the first write of the stream to its end.
    playing: bool,
    /// Kept running after the end of the stream.
    held: bool,
}

impl Hardware {
    async fn close(&mut self) {
        if let Some(player) = self.player.take() {
            report("close", player.stream.stop().await);
        }
    }
}

struct Inner {
    device: AudioDevice,
    settings: Mutex<Settings>,
    /// Counts the changes of the settings.
    revision: AtomicU32,
    /// There is a `Stream`.
    open: AtomicBool,
    hardware: Mutex<Hardware>,
    /// A task is about to bring the hardware to the settings.
    applying: AtomicBool,
}

static OUTPUTS: Mutex<Vec<(DeviceId, Output)>> = Mutex::new(Vec::new());

/// What an audio device plays through, for as long as it is registered: the
/// settings here also apply to later streams, and may change at any time, from
/// any thread and in callbacks of `watch`.
#[derive(Clone)]
pub struct Output(Arc<Inner>);

impl Output {
    /// The one of `device`, the same each time.
    pub fn of(device: &AudioDevice) -> Self {
        let mut outputs = OUTPUTS.lock();
        outputs.retain(|(_, output)| !output.0.device.is_removed());
        if let Some((_, output)) = outputs.iter().find(|(id, _)| *id == device.id()) {
            return output.clone();
        }
        let output = Self(Arc::new(Inner {
            device: device.clone(),
            settings: Mutex::new(Settings {
                config: OutputConfig::default(),
                correction: Correction::default(),
                eq_enabled: true,
                volume: 0,
                muted: false,
            }),
            revision: AtomicU32::new(0),
            open: AtomicBool::new(false),
            hardware: Mutex::new(Hardware::default()),
            applying: AtomicBool::new(false),
        }));
        outputs.push((device.id(), output.clone()));
        output
    }

    pub fn device(&self) -> &AudioDevice {
        &self.0.device
    }

    /// How the board uses the device. `Unsupported` for a volume by hardware
    /// that the device does not have, which changes nothing.
    pub fn configure(&self, config: &OutputConfig) -> Result<()> {
        if config.volume == VolumeControl::Hardware && self.0.device.info().gain.is_none() {
            return Err(Error::Unsupported);
        }
        self.change(|settings| settings.config = *config);
        self.apply_later();
        Ok(())
    }

    /// For what the sound comes out of now, set by the board as that changes.
    pub fn set_correction(&self, correction: &Correction) {
        self.change(|settings| settings.correction = *correction);
    }

    /// Whether the filters of the correction are used, which they are by
    /// default. `mono` always is.
    pub fn set_correction_eq_enabled(&self, enabled: bool) {
        self.change(|settings| settings.eq_enabled = enabled);
    }

    pub fn correction_eq_enabled(&self) -> bool {
        self.0.settings.lock().eq_enabled
    }

    /// `0..=VOLUME_MAX`, linear in dB: 0 is silence, where it starts, and above
    /// `VOLUME_UNITY` it amplifies. Returns before the hardware has it.
    pub fn set_volume(&self, volume: u8) {
        self.change(|settings| settings.volume = volume.min(VOLUME_MAX));
        self.apply_hardware_volume();
    }

    pub fn volume(&self) -> u8 {
        self.0.settings.lock().volume
    }

    pub fn set_muted(&self, muted: bool) {
        self.change(|settings| settings.muted = muted);
        self.apply_hardware_volume();
    }

    pub fn is_muted(&self) -> bool {
        self.0.settings.lock().muted
    }

    /// As `open_async`. Blocks, so not to be called on the thread of the
    /// drivers.
    pub fn open(&self, format: audio::Format) -> Result<Stream> {
        block_on(self.open_async(format))
    }

    /// Starts to play `format`, which has to be one of the device: nothing is
    /// converted. Fails with `InUse` of the device while there is another
    /// stream.
    pub async fn open_async(&self, format: audio::Format) -> Result<Stream> {
        let device = &self.0.device;
        if device.is_removed() {
            return Err(device::Error::Removed.into());
        }
        if !device.info().supports(&format) {
            return Err(device::Error::Unsupported.into());
        }
        let chain = Chain::new(format)?;
        if self.0.open.swap(true, Ordering::AcqRel) {
            return Err(device::Error::InUse.into());
        }
        let claim = Claim(self);
        let mut hardware = self.0.hardware.lock_async().await;
        self.silence(&mut hardware).await;
        hardware.epoch = hardware.epoch.wrapping_add(1);
        hardware.held = false;
        let mut player = match hardware.player.take() {
            Some(player) => player,
            None => Player::new(device, format)?,
        };
        player.apply(self.level(false)).await;
        player.start(format).await?;
        let stream = Some(player.stream.clone());
        hardware.player = Some(player);
        core::mem::forget(claim);
        Ok(Stream { output: self.clone(), stream, epoch: hardware.epoch, playing: false, chain })
    }

    fn change(&self, change: impl FnOnce(&mut Settings)) {
        change(&mut self.0.settings.lock());
        self.0.revision.fetch_add(1, Ordering::Release);
    }

    fn apply_hardware_volume(&self) {
        let is_hardware = self.0.settings.lock().is_hardware();
        if is_hardware {
            self.apply_later();
        }
    }

    fn apply_later(&self) {
        if !self.0.open.load(Ordering::Acquire) || self.0.applying.swap(true, Ordering::AcqRel) {
            return;
        }
        let output = self.clone();
        device::spawn(async move {
            let mut hardware = output.0.hardware.lock_async().await;
            output.0.applying.store(false, Ordering::Release);
            output.apply(&mut hardware).await;
        });
    }

    fn level(&self, playing: bool) -> Level {
        let info = self.0.device.info();
        let settings = self.0.settings.lock();
        let is_hardware = settings.is_hardware();
        let gain_db = info.gain.map(|gain| {
            let db = match settings.volume {
                _ if !is_hardware => 0.0,
                0 => gain.min_db,
                volume => volume_db(volume).min(0.0),
            };
            db.clamp(gain.min_db, gain.max_db)
        });
        Level { gain_db, muted: info.mute.map(|_| !playing || (is_hardware && settings.is_silent())) }
    }

    async fn apply(&self, hardware: &mut Hardware) {
        let level = self.level(hardware.playing);
        if let Some(player) = &mut hardware.player {
            player.apply(level).await;
        }
    }

    /// Ends what the last stream plays.
    async fn silence(&self, hardware: &mut Hardware) {
        if !hardware.playing {
            return;
        }
        let Some(stream) = hardware.player.as_ref().map(|player| player.stream.clone()) else { return };
        // A fade of the device also has an effect on what is still queued.
        let fades = self.0.device.info().mute.is_some_and(|mute| mute.fades);
        if !fades {
            report("drain", stream.drain().await);
        }
        hardware.playing = false;
        self.apply(hardware).await;
        if fades {
            report("drain", stream.drain().await);
        }
    }

    /// Ends the stream of `epoch`, if no other came after it.
    async fn end(&self, epoch: u32) {
        let mut hardware = self.0.hardware.lock_async().await;
        if hardware.epoch != epoch || hardware.held {
            return;
        }
        self.silence(&mut hardware).await;
        let delay = self.0.settings.lock().config.close_delay;
        if delay.is_zero() {
            return hardware.close().await;
        }
        hardware.held = true;
        drop(hardware);
        let Some(until) = Instant::now().checked_add(delay) else { return };
        let output = self.clone();
        device::spawn(async move {
            sleep_until(until).await;
            let mut hardware = output.0.hardware.lock_async().await;
            if hardware.epoch == epoch {
                hardware.close().await;
            }
        });
    }

    /// Closes the outputs whose clocks run at `rate`, and which no one has open
    /// but their `close_delay`, or the end of what a dropped stream plays.
    pub(crate) async fn end_unused(rate: u32) {
        let outputs: Vec<Self> = OUTPUTS.lock().iter().map(|(_, output)| output.clone()).collect();
        for output in outputs {
            let mut hardware = output.0.hardware.lock_async().await;
            if !output.0.open.load(Ordering::Acquire) && output.0.device.clock_rate() == Some(rate) {
                output.silence(&mut hardware).await;
                hardware.close().await;
            }
        }
    }
}

fn report(what: &str, result: device::Result<()>) {
    match result {
        Ok(()) | Err(device::Error::Removed) => {}
        Err(error) => devkit::error!("audio output: {what}: {error:?}"),
    }
}

/// Lets go of the output if the stream does not open.
struct Claim<'a>(&'a Output);

impl Drop for Claim<'_> {
    fn drop(&mut self) {
        self.0.0.open.store(false, Ordering::Release);
    }
}

/// Plays PCM through an `Output`: with its correction, its volume, and a fade
/// from silence at the first write. Dropping it ends it in the background:
/// what was not played yet fades out if the device can do that, else it plays
/// to its end.
pub struct Stream {
    output: Output,
    /// `None` once it ended.
    stream: Option<Arc<audio::Stream>>,
    epoch: u32,
    playing: bool,
    chain: Chain,
}

impl Stream {
    pub fn output(&self) -> &Output {
        &self.output
    }

    pub fn format(&self) -> audio::Format {
        self.chain.format
    }

    /// That of the samples to write: S32 for the 24 bits of a device.
    pub fn sample_format(&self) -> Format {
        self.chain.layout.format()
    }

    /// Whole frames of `sample_format`. Blocks while the device is full, so not
    /// to be called on the thread of the drivers.
    pub fn write<S: Sample>(&mut self, pcm: &[S]) -> Result<()> {
        block_on(self.write_async(pcm))
    }

    /// As `write`. Returns once all was taken, not played. If it is dropped,
    /// some was.
    pub async fn write_async<S: Sample>(&mut self, pcm: &[S]) -> Result<()> {
        let channels = usize::from(self.chain.format.channels);
        if S::FORMAT != self.sample_format() || !pcm.len().is_multiple_of(channels) {
            return Err(Error::InvalidArgument);
        }
        let Some(stream) = self.stream.clone().filter(|_| !pcm.is_empty()) else { return Ok(()) };
        if !self.playing {
            let mut hardware = self.output.0.hardware.lock_async().await;
            hardware.playing = true;
            self.output.apply(&mut hardware).await;
            self.playing = true;
        }
        // Each chunk is written before the next one is processed, which the
        // device may not have the time for if it is empty.
        for chunk in pcm.chunks(CHUNK_FRAMES * channels) {
            self.chain.adopt(&self.output.0);
            stream.write_async(self.chain.process(chunk)).await?;
        }
        Ok(())
    }

    pub(crate) fn write_pcm(&mut self, pcm: Pcm<'_>) -> Result<()> {
        match pcm {
            Pcm::S16(pcm) => self.write(pcm),
            Pcm::S32(pcm) => self.write(pcm),
        }
    }

    /// How many frames were written and not played yet.
    pub fn queued(&self) -> usize {
        self.stream.as_ref().map_or(0, |stream| stream.queued())
    }

    /// Returns once all that was written has been played. Blocks as `write`.
    pub fn drain(&self) -> Result<()> {
        block_on(self.drain_async())
    }

    pub async fn drain_async(&self) -> Result<()> {
        if let Some(stream) = &self.stream {
            stream.drain().await?;
        }
        Ok(())
    }

    /// As `close_async`. Blocks as `write`.
    pub fn close(self) -> Result<()> {
        block_on(self.close_async())
    }

    /// Plays what was written to its end, then returns once the device is
    /// closed, or silent if the output has a `close_delay`.
    pub async fn close_async(mut self) -> Result<()> {
        let drained = self.drain_async().await;
        // The device has to be free for others once this returns.
        drop(self.stream.take());
        let ending = Ending { output: &self.output, epoch: self.epoch };
        self.output.end(self.epoch).await;
        core::mem::forget(ending);
        self.output.0.open.store(false, Ordering::Release);
        drained
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        if self.stream.take().is_some() {
            drop(Ending { output: &self.output, epoch: self.epoch });
        }
    }
}

/// Ends a stream in the background when dropped.
struct Ending<'a> {
    output: &'a Output,
    epoch: u32,
}

impl Drop for Ending<'_> {
    fn drop(&mut self) {
        let (output, epoch) = (self.output.clone(), self.epoch);
        output.0.open.store(false, Ordering::Release);
        device::spawn(async move { output.end(epoch).await });
    }
}

/// From the PCM of a stream to the bytes of the device.
struct Chain {
    format: audio::Format,
    layout: PcmLayout,
    revision: Option<u32>,
    eq: Option<(Eq<i32>, EqControl, usize)>,
    eq_on: bool,
    mono: bool,
    /// `None` if the volume is the device's.
    gain: Option<(Gain<i32>, GainControl)>,
    /// The device's volume cannot silence it.
    silent: bool,
    work: Vec<i32, Caps>,
    out: Vec<u8, Caps>,
}

pub(crate) fn zeroed<T: Copy + Default>(len: usize) -> Result<Vec<T, Caps>> {
    let mut vec = heap::try_vec(len, Caps::DEFAULT)?;
    vec.resize(len, T::default());
    Ok(vec)
}

impl Chain {
    fn new(format: audio::Format) -> Result<Self> {
        crate::sample::check_channels(format.channels)?;
        let layout = PcmLayout::from(format.sample);
        let samples = CHUNK_FRAMES * usize::from(format.channels);
        Ok(Self {
            format,
            layout,
            revision: None,
            eq: None,
            eq_on: false,
            mono: false,
            gain: None,
            silent: false,
            work: zeroed(samples)?,
            out: zeroed(samples * layout.bytes())?,
        })
    }

    /// Takes the settings if they changed.
    fn adopt(&mut self, output: &Inner) {
        let revision = output.revision.load(Ordering::Acquire);
        if self.revision == Some(revision) {
            return;
        }
        let fade_ms = if self.revision.is_none() { OPEN_FADE_MS } else { VOLUME_FADE_MS };
        self.revision = Some(revision);
        let (correction, eq_enabled, is_hardware, gain, silent) = {
            let settings = output.settings.lock();
            (settings.correction, settings.eq_enabled, settings.is_hardware(), settings.gain(), settings.is_silent())
        };
        self.mono = correction.mono && self.format.channels > 1;
        self.silent = is_hardware && silent && output.device.info().mute.is_none();
        if let Err(error) = self.set_filters(if eq_enabled { correction.filters } else { &[] }) {
            devkit::error!("audio output: no correction: {error:?}");
        }
        if is_hardware {
            self.gain = None;
        } else if let Err(error) = self.set_gain(gain, fade_ms) {
            devkit::error!("audio output: no volume, so silent: {error:?}");
            self.silent = true;
        }
    }

    fn set_filters(&mut self, filters: &[Filter]) -> Result<()> {
        self.eq_on = false;
        if filters.is_empty() {
            if let Some((_, control, _)) = &self.eq {
                control.set_enabled(false);
            }
            return Ok(());
        }
        let mut biquads = heap::try_vec(filters.len(), Caps::DEFAULT)?;
        biquads.extend(filters.iter().filter_map(|filter| filter.biquad(self.format.rate)));
        if self.eq.as_ref().is_none_or(|(_, _, stages)| *stages < filters.len()) {
            let config = EqConfig {
                channels: self.format.channels,
                max_stages: filters.len(),
                enabled: false,
                caps: Caps::DEFAULT,
            };
            let (eq, control) = Eq::new(&config)?;
            self.eq = Some((eq, control, filters.len()));
        }
        if let Some((_, control, _)) = &self.eq {
            control.set_biquads(&biquads)?;
            control.set_enabled(true);
            self.eq_on = true;
        }
        Ok(())
    }

    fn set_gain(&mut self, gain: f32, fade_ms: u32) -> Result<()> {
        if self.gain.is_none() {
            let audio::Format { rate, channels, .. } = self.format;
            self.gain = Some(Gain::new(&GainConfig { channels, sample_rate: rate, gain: 0.0, caps: Caps::DEFAULT })?);
        }
        if let Some((_, control)) = &self.gain {
            control.set(gain, fade_ms);
        }
        Ok(())
    }

    fn process<S: Sample>(&mut self, pcm: &[S]) -> &[u8] {
        let out = &mut self.out[..pcm.len() * self.layout.bytes()];
        if self.silent {
            out.fill(0);
        } else if !self.eq_on && !self.mono && self.gain.is_none() {
            convert::to_pcm(pcm, out, self.layout);
        } else {
            let work = &mut self.work[..pcm.len()];
            convert::convert(pcm, work);
            // Also without filters, for it to start anew with the next ones.
            if let Some((eq, ..)) = &mut self.eq {
                eq.process_in_place(work);
            }
            if self.mono {
                average(work, usize::from(self.format.channels));
            }
            if let Some((gain, _)) = &mut self.gain {
                gain.process_in_place(work);
            }
            convert::to_pcm(work, out, self.layout);
        }
        out
    }
}

fn average(pcm: &mut [i32], channels: usize) {
    if channels == 2 {
        for frame in pcm.as_chunks_mut::<2>().0 {
            *frame = [((i64::from(frame[0]) + i64::from(frame[1])) >> 1) as i32; 2];
        }
        return;
    }
    for frame in pcm.chunks_exact_mut(channels) {
        let sum: i64 = frame.iter().map(|&sample| i64::from(sample)).sum();
        frame.fill((sum / channels as i64) as i32);
    }
}

#[cfg(test)]
mod tests;

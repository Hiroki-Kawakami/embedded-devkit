/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::sync::{Arc, Weak};
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

use devkit::device::audio::{self, AudioInput, InputConfig, InputStream, Source};
use devkit::device::{self, DeviceId};
use devkit::executor::block_on;
use devkit::heap::Caps;
use devkit::sync::Mutex;

use crate::convert::{self, PcmLayout};
use crate::output::{Output, zeroed};
use crate::{Error, Format, Result, Sample};

const CHUNK_FRAMES: usize = 256;

struct Inner {
    device: AudioInput,
    gains: Mutex<Vec<(Source, f32)>>,
    /// That of the last `Stream`. Locked while one opens, and while a task has
    /// it, so that a device is not in use for longer than its `Stream`.
    stream: Mutex<Weak<InputStream>>,
    /// A task is about to bring the hardware to the gains.
    applying: AtomicBool,
}

static INPUTS: Mutex<Vec<(DeviceId, Input)>> = Mutex::new(Vec::new());

/// What an audio input records through, for as long as it is registered: the
/// gains here also apply to later streams, and may change at any time and from
/// any thread.
#[derive(Clone)]
pub struct Input(Arc<Inner>);

impl Input {
    /// The one of `device`, the same each time.
    pub fn of(device: &AudioInput) -> Self {
        let mut inputs = INPUTS.lock();
        inputs.retain(|(_, input)| !input.0.device.is_removed());
        if let Some((_, input)) = inputs.iter().find(|(id, _)| *id == device.id()) {
            return input.clone();
        }
        let input = Self(Arc::new(Inner {
            device: device.clone(),
            gains: Mutex::new(Vec::new()),
            stream: Mutex::new(Weak::new()),
            applying: AtomicBool::new(false),
        }));
        inputs.push((device.id(), input.clone()));
        input
    }

    pub fn device(&self) -> &AudioInput {
        &self.0.device
    }

    /// Returns before the hardware has it, which takes the nearest step.
    /// `Unsupported` for a source that the device does not have, or whose gain is
    /// fixed, and `InvalidArgument` out of its range.
    pub fn set_gain(&self, source: Source, db: f32) -> Result<()> {
        let gain = self.0.device.info().gain(source).ok_or(Error::Unsupported)?;
        if !(gain.min_db..=gain.max_db).contains(&db) {
            return Err(Error::InvalidArgument);
        }
        {
            let mut gains = self.0.gains.lock();
            match gains.iter_mut().find(|(other, _)| *other == source) {
                Some((_, gain)) => *gain = db,
                None => gains.push((source, db)),
            }
        }
        self.apply_later();
        Ok(())
    }

    /// `None` while it is that of the board.
    pub fn gain(&self, source: Source) -> Option<f32> {
        self.0.gains.lock().iter().find(|(other, _)| *other == source).map(|&(_, db)| db)
    }

    /// As `open_async`. Blocks, so not to be called on the thread of the
    /// drivers.
    pub fn open(&self, config: &InputConfig<'_>) -> Result<Stream> {
        block_on(self.open_async(config))
    }

    /// Starts to record what `config` tells, which has to be something that the
    /// device can do: nothing is converted. Outputs whose clocks it needs at
    /// another rate are closed if only their `close_delay` keeps them open. Fails
    /// with `InUse` of the device while there is another stream, or something
    /// plays at another rate.
    pub async fn open_async(&self, config: &InputConfig<'_>) -> Result<Stream> {
        let device = &self.0.device;
        let layout = PcmLayout::from(config.sample);
        let mut last = self.0.stream.lock_async().await;
        let stream = Arc::new(InputStream::new(device, config)?);
        let work = zeroed(CHUNK_FRAMES * stream.format().frame_bytes())?;
        self.apply(&stream).await?;
        let mut started = stream.start().await;
        if started == Err(device::Error::InUse)
            && let Some(rate) = device.clock_rate().filter(|&rate| rate != config.rate)
        {
            Output::end_unused(rate).await;
            started = stream.start().await;
        }
        started?;
        *last = Arc::downgrade(&stream);
        Ok(Stream { input: self.clone(), stream, layout, work })
    }

    fn apply_later(&self) {
        let is_closed = self.0.stream.try_lock().is_some_and(|last| last.strong_count() == 0);
        if is_closed || self.0.applying.swap(true, Ordering::AcqRel) {
            return;
        }
        let input = self.clone();
        device::spawn(async move {
            let last = input.0.stream.lock_async().await;
            input.0.applying.store(false, Ordering::Release);
            if let Some(stream) = last.upgrade()
                && let Err(error) = input.apply(&stream).await
                && error != device::Error::Removed
            {
                devkit::error!("audio input: gain: {error:?}");
            }
        });
    }

    async fn apply(&self, stream: &InputStream) -> device::Result<()> {
        for &source in stream.sources() {
            if let Some(db) = self.gain(source) {
                stream.set_gain(source, db).await?;
            }
        }
        Ok(())
    }
}

/// Records through an `Input`, until it is closed or dropped, which does not
/// wait for the device.
pub struct Stream {
    input: Input,
    stream: Arc<InputStream>,
    layout: PcmLayout,
    work: Vec<u8, Caps>,
}

impl Stream {
    pub fn input(&self) -> &Input {
        &self.input
    }

    pub fn format(&self) -> audio::Format {
        self.stream.format()
    }

    /// That of each channel.
    pub fn sources(&self) -> &[Source] {
        self.stream.sources()
    }

    /// That of the samples to read: S32 for the 24 bits of a device.
    pub fn sample_format(&self) -> Format {
        self.layout.format()
    }

    /// Whole frames of `sample_format`. Blocks until `pcm` is full, so not to be
    /// called on the thread of the drivers.
    pub fn read<S: Sample>(&mut self, pcm: &mut [S]) -> Result<()> {
        block_on(self.read_async(pcm))
    }

    /// As `read`. If it is dropped, what it has read is gone.
    pub async fn read_async<S: Sample>(&mut self, pcm: &mut [S]) -> Result<()> {
        let channels = usize::from(self.format().channels);
        if S::FORMAT != self.sample_format() || !pcm.len().is_multiple_of(channels) {
            return Err(Error::InvalidArgument);
        }
        for chunk in pcm.chunks_mut(CHUNK_FRAMES * channels) {
            let bytes = &mut self.work[..chunk.len() * self.layout.bytes()];
            self.stream.read_async(bytes).await?;
            convert::from_pcm(bytes, self.layout, chunk);
        }
        Ok(())
    }

    /// How many frames were dropped so far, the oldest first, as they were not
    /// read in time.
    pub fn lost(&self) -> u64 {
        self.stream.lost()
    }

    /// As `close_async`. Blocks as `read`.
    pub fn close(self) -> Result<()> {
        block_on(self.close_async())
    }

    /// Returns once the device is closed.
    pub async fn close_async(self) -> Result<()> {
        // For the device to be free for others once this returns.
        let _last = self.input.0.stream.lock_async().await;
        Ok(self.stream.stop().await?)
    }
}

#[cfg(test)]
mod tests;

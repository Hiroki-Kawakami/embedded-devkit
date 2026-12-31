/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A codec on an I2S line, as the driver of an audio device.
 */

#![cfg_attr(not(test), no_std)]

extern crate alloc;

use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::future::Future;
use core::task::{Context, Poll};
use core::time::Duration;

use devkit::device::audio::{Channels, Driver, Format, FormatRange, Gain, Mute, Sample, Samples};
use devkit::device::{Error, Result};
use devkit::hal::i2s::{self, Bus, Ring, Transmitter};
use devkit::sync::{Mutex, Spinlock};

/// What a driver of a codec tells, and does to the chip. The futures are called
/// one at a time, in the order they are in here, and in the opposite one to
/// close. Steps that a chip does not need do nothing.
pub trait Codec: Send + Sync + 'static {
    fn formats(&self) -> FormatRange;

    fn gain(&self) -> Option<Gain> {
        None
    }

    fn mute(&self) -> Option<Mute> {
        None
    }

    /// The clocks do not run yet, unless others on the bus use them. Leaves the
    /// chip muted, if it has a `mute`.
    fn power_on(&self) -> impl Future<Output = Result<()>> + Send {
        async { Ok(()) }
    }

    /// Before the clocks run at the rate of `format`. Also called without
    /// `power_on`, after `disable_output`, to change the format.
    fn configure(&self, format: &Format) -> impl Future<Output = Result<()>> + Send;

    /// The clocks run. Returns once amplifiers can be turned on without noise.
    fn enable_output(&self) -> impl Future<Output = Result<()>> + Send {
        async { Ok(()) }
    }

    /// The clocks still run. Also called if `enable_output` was not.
    fn disable_output(&self) -> impl Future<Output = Result<()>> + Send {
        async { Ok(()) }
    }

    fn power_off(&self) -> impl Future<Output = Result<()>> + Send {
        async { Ok(()) }
    }

    /// See `devkit::device::audio::Driver::set_gain`.
    fn set_gain(&self, db: f32) -> impl Future<Output = Result<()>> + Send {
        let _ = db;
        async { Err(Error::Unsupported) }
    }

    /// See `devkit::device::audio::Driver::set_mute`.
    fn set_mute(&self, muted: bool) -> impl Future<Output = Result<()>> + Send {
        let _ = muted;
        async { Err(Error::Unsupported) }
    }
}

/// How much is buffered, in internal memory, while the device is open. What is
/// written after silence is heard `blocks` times `block` later.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Buffer {
    pub block: Duration,
    /// At least 2.
    pub blocks: usize,
}

pub struct I2sAudio<B: Bus, C> {
    formats: FormatRange,
    transmitter: Mutex<Transmitter<B>>,
    codec: C,
    buffer: Buffer,
    /// While the transmitter runs.
    ring: Spinlock<Option<Arc<Ring>>>,
}

impl<B: Bus, C: Codec> I2sAudio<B, C> {
    /// `InvalidArgument` if there is no format that both the line and the codec
    /// have.
    pub fn new(transmitter: Transmitter<B>, codec: C, buffer: Buffer) -> Result<Self> {
        let formats = common(transmitter.formats(), &codec.formats()).ok_or(Error::InvalidArgument)?;
        let (transmitter, ring) = (Mutex::new(transmitter), Spinlock::new(None));
        Ok(Self { formats, transmitter, codec, buffer, ring })
    }

    pub fn codec(&self) -> &C {
        &self.codec
    }

    fn ring(&self) -> Option<Arc<Ring>> {
        self.ring.with(|ring| ring.clone())
    }

    fn stop(&self, transmitter: &mut Transmitter<B>) {
        transmitter.stop();
        // Dropped outside the critical section.
        let _ring = self.ring.with(Option::take);
    }
}

fn common(line: &i2s::Formats, codec: &FormatRange) -> Option<FormatRange> {
    let rates = *line.rates.start().max(codec.rates.start())..=*line.rates.end().min(codec.rates.end());
    let mut samples = Samples::empty();
    for (bits, sample) in [(16, Samples::S16), (24, Samples::S24), (32, Samples::S32)] {
        samples.set(sample, line.bits.contains(&bits));
    }
    let channels = line.channels.iter().fold(Channels::empty(), |all, &count| all | Channels::of(count));
    let common = FormatRange { rates, samples: samples & codec.samples, channels: channels & codec.channels };
    (!common.rates.is_empty() && !common.samples.is_empty() && !common.channels.is_empty()).then_some(common)
}

fn line_format(format: &Format) -> i2s::Format {
    let bits = match format.sample {
        Sample::S16 => 16,
        Sample::S24 => 24,
        Sample::S32 => 32,
    };
    i2s::Format { rate: format.rate, bits, channels: format.channels }
}

impl<B: Bus, C: Codec> Driver for I2sAudio<B, C> {
    fn formats(&self) -> Vec<FormatRange> {
        vec![self.formats.clone()]
    }

    fn gain(&self) -> Option<Gain> {
        self.codec.gain()
    }

    fn mute(&self) -> Option<Mute> {
        self.codec.mute()
    }

    async fn open(&self, format: &Format) -> Result<()> {
        let mut transmitter = self.transmitter.lock_async().await;
        if self.ring().is_some() {
            self.codec.disable_output().await?;
            self.stop(&mut transmitter);
        } else {
            self.codec.power_on().await?;
        }
        self.codec.configure(format).await?;
        let frames = (u128::from(format.rate) * self.buffer.block.as_micros()).div_ceil(1_000_000) as usize;
        let ring = Ring::new(&line_format(format), frames, self.buffer.blocks).map_err(|_| Error::NoMemory)?;
        let ring = Arc::new(ring);
        transmitter.start(&ring)?;
        self.ring.with(|playing| *playing = Some(ring));
        self.codec.enable_output().await
    }

    async fn close(&self) -> Result<()> {
        let mut transmitter = self.transmitter.lock_async().await;
        let disabled = self.codec.disable_output().await;
        self.stop(&mut transmitter);
        let off = self.codec.power_off().await;
        disabled.and(off)
    }

    fn poll_write(&self, cx: &mut Context<'_>, data: &[u8]) -> Poll<Result<usize>> {
        match self.ring() {
            Some(ring) => ring.poll_write(cx, data).map(Ok),
            None => Poll::Ready(Err(Error::InvalidArgument)),
        }
    }

    async fn drain(&self) -> Result<()> {
        if let Some(ring) = self.ring() {
            ring.drain().await;
        }
        Ok(())
    }

    fn queued(&self) -> usize {
        self.ring().map_or(0, |ring| ring.queued())
    }

    async fn set_gain(&self, db: f32) -> Result<()> {
        self.codec.set_gain(db).await
    }

    async fn set_mute(&self, muted: bool) -> Result<()> {
        self.codec.set_mute(muted).await
    }
}

#[cfg(test)]
mod tests;

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A codec that sends on an I2S line, as the driver of an audio input.
 */

use alloc::sync::Arc;
use core::future::Future;
use core::task::{Context, Poll};

use devkit::device::audio::{Format, FormatRange, Gain, InputDriver, Inputs};
use devkit::device::{Error, Result};
use devkit::hal::i2s::{self, ReceiveBus, ReceiveRing, Receiver, SharedBus};
use devkit::sync::{Mutex, Spinlock};

use crate::{Buffer, block_frames, common, line_error, line_format};

/// What a driver of a codec tells, and does to the chip. The futures are called
/// one at a time, in the order they are in here, and in the opposite one to
/// close. Steps that a chip does not need do nothing.
pub trait InputCodec: Send + Sync + 'static {
    /// The channels are how many inputs can be recorded at once.
    fn formats(&self) -> FormatRange;

    /// How many samples a frame on the line has, whichever inputs are recorded.
    fn slots(&self) -> u8;

    /// Where in a frame the samples of an input are, from 0. `None` if there is
    /// no such input.
    fn slot(&self, input: u8) -> Option<u8>;

    fn gain(&self) -> Option<Gain> {
        None
    }

    /// The clocks do not run yet, unless others on the bus use them.
    fn power_on(&self) -> impl Future<Output = Result<()>> + Send {
        async { Ok(()) }
    }

    /// Before the clocks run at the rate of `format`. Sets the inputs that are
    /// recorded and their gains.
    fn configure(&self, format: &Format, inputs: &Inputs) -> impl Future<Output = Result<()>> + Send;

    /// The clocks run. Returns once what is recorded is free of noise.
    fn enable_input(&self) -> impl Future<Output = Result<()>> + Send {
        async { Ok(()) }
    }

    /// The clocks still run. Also called if `enable_input` was not.
    fn disable_input(&self) -> impl Future<Output = Result<()>> + Send {
        async { Ok(()) }
    }

    fn power_off(&self) -> impl Future<Output = Result<()>> + Send {
        async { Ok(()) }
    }

    /// See `devkit::device::audio::InputDriver::set_gain`, with the number of the
    /// input.
    fn set_gain(&self, input: u8, db: f32) -> impl Future<Output = Result<()>> + Send {
        let _ = (input, db);
        async { Err(Error::Unsupported) }
    }
}

/// While the receiver runs.
#[derive(Clone)]
struct Recording {
    ring: Arc<ReceiveRing>,
    /// The input of each channel.
    inputs: [u8; Inputs::MAX],
    channels: u8,
}

pub struct I2sAudioInput<B: ReceiveBus, C> {
    formats: FormatRange,
    receiver: Mutex<Receiver<B>>,
    bus: Arc<SharedBus<B>>,
    codec: C,
    buffer: Buffer,
    recording: Spinlock<Option<Recording>>,
}

impl<B: ReceiveBus, C: InputCodec> I2sAudioInput<B, C> {
    /// `InvalidArgument` if the line cannot receive the slots of the codec, or
    /// there is no rate or sample that both have.
    pub fn new(receiver: Receiver<B>, codec: C, buffer: Buffer) -> Result<Self> {
        let formats = codec.formats();
        if !receiver.formats().channels.contains(&codec.slots()) {
            return Err(Error::InvalidArgument);
        }
        let formats = common(receiver.formats(), &formats, formats.channels).ok_or(Error::InvalidArgument)?;
        let bus = receiver.bus().clone();
        Ok(Self { formats, receiver: Mutex::new(receiver), bus, codec, buffer, recording: Spinlock::new(None) })
    }

    pub fn codec(&self) -> &C {
        &self.codec
    }

    fn recording(&self) -> Option<Recording> {
        self.recording.with(|recording| recording.clone())
    }
}

impl<B: ReceiveBus, C: InputCodec> InputDriver for I2sAudioInput<B, C> {
    fn formats(&self) -> FormatRange {
        self.formats.clone()
    }

    fn gain(&self) -> Option<Gain> {
        self.codec.gain()
    }

    async fn open(&self, format: &Format, inputs: &Inputs) -> Result<()> {
        let slots = self.codec.slots();
        let list = inputs.as_slice();
        if !list.iter().all(|input| self.codec.slot(input.number).is_some_and(|slot| slot < slots)) {
            return Err(Error::InvalidArgument);
        }
        let mut receiver = self.receiver.lock_async().await;
        self.codec.power_on().await?;
        self.codec.configure(format, inputs).await?;
        let line = i2s::Format { channels: slots, ..line_format(format) };
        let ring = ReceiveRing::new(&line, block_frames(format.rate, &self.buffer), self.buffer.blocks)
            .map_err(|_| Error::NoMemory)?;
        let ring = Arc::new(ring);
        receiver.start(&ring).map_err(line_error)?;
        let mut recording = Recording { ring: ring.clone(), inputs: [0; _], channels: format.channels };
        for (number, input) in recording.inputs.iter_mut().zip(list) {
            *number = input.number;
        }
        self.recording.with(|slot| *slot = Some(recording));
        self.codec.enable_input().await?;
        ring.skip();
        Ok(())
    }

    async fn close(&self) -> Result<()> {
        let mut receiver = self.receiver.lock_async().await;
        let disabled = self.codec.disable_input().await;
        receiver.stop();
        // Dropped outside the critical section.
        let _recording = self.recording.with(Option::take);
        let off = self.codec.power_off().await;
        disabled.and(off)
    }

    fn poll_read(&self, cx: &mut Context<'_>, data: &mut [u8]) -> Poll<Result<usize>> {
        let Some(recording) = self.recording() else { return Poll::Ready(Err(Error::InvalidArgument)) };
        let format = recording.ring.format();
        let sample = usize::from(format.bits / 8);
        let channels = usize::from(recording.channels);
        // Checked in `open`.
        let slots = recording.inputs.map(|input| usize::from(self.codec.slot(input).unwrap_or(0)) * sample);
        let mut len = 0;
        let taken = recording.ring.poll_read(cx, |line| {
            let frames = data.chunks_exact_mut(channels * sample).zip(line.chunks_exact(format.frame_bytes()));
            let count = frames.len();
            for (to, from) in frames {
                for (to, &start) in to.chunks_exact_mut(sample).zip(&slots) {
                    to.copy_from_slice(&from[start..start + sample]);
                }
            }
            len = count * channels * sample;
            count * format.frame_bytes()
        });
        taken.map(|_| Ok(len))
    }

    fn lost(&self) -> u64 {
        self.recording().map_or(0, |recording| recording.ring.lost())
    }

    async fn set_gain(&self, channel: u8, db: f32) -> Result<()> {
        let recording = self.recording().filter(|recording| channel < recording.channels);
        let input = recording.ok_or(Error::InvalidArgument)?.inputs[usize::from(channel)];
        self.codec.set_gain(input, db).await
    }

    fn clock_rate(&self) -> Option<u32> {
        self.bus.rate()
    }
}

#[cfg(test)]
mod tests;

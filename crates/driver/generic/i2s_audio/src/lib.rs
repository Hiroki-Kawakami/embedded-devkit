/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A codec on an I2S line, as the driver of an audio device or an audio input.
 */

#![cfg_attr(not(test), no_std)]

extern crate alloc;

use core::time::Duration;

use devkit::device::Error;
use devkit::device::audio::{Channels, Format, FormatRange, Sample, Samples};
use devkit::hal;
use devkit::hal::i2s;

mod input;
mod output;

pub use input::{I2sAudioInput, InputCodec};
pub use output::{Codec, I2sAudio};

/// How much is buffered, in internal memory, while the device is open. What is
/// written after silence is heard `blocks` times `block` later. What is recorded
/// is kept for one `block` less, and comes a `block` at a time.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Buffer {
    pub block: Duration,
    /// At least 2.
    pub blocks: usize,
}

/// What both have, with those of `channels` that the codec has.
fn common(line: &i2s::Formats, codec: &FormatRange, channels: Channels) -> Option<FormatRange> {
    let rates = *line.rates.start().max(codec.rates.start())..=*line.rates.end().min(codec.rates.end());
    let mut samples = Samples::empty();
    for (bits, sample) in [(16, Samples::S16), (24, Samples::S24), (32, Samples::S32)] {
        samples.set(sample, line.bits.contains(&bits));
    }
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

fn block_frames(rate: u32, buffer: &Buffer) -> usize {
    (u128::from(rate) * buffer.block.as_micros()).div_ceil(1_000_000) as usize
}

fn line_error(error: hal::Error) -> Error {
    match error {
        hal::Error::InUse => Error::InUse,
        error => error.into(),
    }
}

#[cfg(test)]
mod tests;

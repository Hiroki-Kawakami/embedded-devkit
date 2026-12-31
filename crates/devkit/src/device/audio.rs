/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Audio outputs that play PCM, and inputs that record it.
 */

use alloc::boxed::Box;
use core::future::Future;
use core::ops::RangeInclusive;
use core::pin::Pin;

use super::{Error, Result};
use crate::math::round;
use crate::time::Duration;

mod input;
mod output;

pub use input::{
    AudioInput, AudioInputClass, DynInputDriver, Input, InputConfig, InputDriver, InputInfo, InputRouting,
    InputRoutingInfo, InputStream, Inputs, Recorder, Source, SourceType,
};
pub(super) use output::quiesce_all;
pub use output::{
    AudioClass, AudioDevice, Driver, DynDriver, Info, Jack, Mute, OutputRouting, OutputRoutingInfo, Outputs,
    PinDetect, Polled, Selection, Stream, Waited,
};

const RETRY: Duration = Duration::from_millis(500);

type Operation<'a> = Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>>;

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

/// Formats that a device plays or records: any combination of these.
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

/// A gain in the hardware.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Gain {
    pub min_db: f32,
    pub max_db: f32,
    pub step_db: f32,
    /// Changes gradually, not at once.
    pub fades: bool,
}

impl Gain {
    fn is_valid(&self) -> bool {
        self.min_db <= self.max_db && self.step_db > 0.0
    }

    /// The step next to `db`.
    fn step(&self, db: f32) -> Result<f32> {
        if !(self.min_db..=self.max_db).contains(&db) {
            return Err(Error::InvalidArgument);
        }
        Ok((self.min_db + round((db - self.min_db) / self.step_db) * self.step_db).min(self.max_db))
    }
}

#[cfg(test)]
mod tests;

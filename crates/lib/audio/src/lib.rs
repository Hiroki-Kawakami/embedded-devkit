/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Processing of PCM audio, a graph that connects it, codecs, and the outputs
 * and inputs of audio devices.
 */

#![cfg_attr(not(test), no_std)]
#![feature(allocator_ext)]
#![allow(clippy::excessive_precision, clippy::int_plus_one, clippy::needless_range_loop, clippy::precedence)]

extern crate alloc;

pub mod aac;
pub mod adpcm;
pub mod alac;
mod align;
mod bits;
mod codec;
pub mod convert;
pub mod drift;
pub mod eq;
mod error;
pub mod fifo;
pub mod flac;
pub mod gain;
pub mod graph;
pub mod input;
mod math;
pub mod mixer;
pub mod mp3;
pub mod opus;
pub mod output;
pub mod resampler;
mod sample;
mod sync;
#[cfg(test)]
mod tests;

pub use codec::{Decoder, Encoder};
pub use error::{Error, Result};
pub use input::Input;
pub use output::Output;
pub use sample::{Format, MAX_CHANNELS, Pcm, PcmMut, Sample};

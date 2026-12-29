/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Where the audio output is and its registers. The simulator compiles this file
 * too, so it depends on nothing.
 */

pub const ADDRESS: usize = 0x1000_9000;
/// Its source at the PLIC, which is on while `EVENTS` is not 0.
pub const INTERRUPT: usize = 6;

/// Writing 1 tells that the program uses it.
pub const ENABLE: usize = 0x00;
/// What happened. Writing clears the bits that are 1.
pub const EVENTS: usize = 0x04;

/// Of the PCM in memory: interleaved, little-endian, without gaps.
pub const RATE: usize = 0x10;
/// Of a sample: 16, 24 or 32.
pub const BITS: usize = 0x14;
pub const CHANNELS: usize = 0x18;
/// Of the first block. The others follow without gaps.
pub const BUFFER: usize = 0x1c;
/// Whole frames.
pub const BLOCK_BYTES: usize = 0x20;
pub const BLOCKS: usize = 0x24;
/// Writing 1 plays the blocks over and over, from the first one on. Each is
/// read as it starts. 0 stops, after which memory is not read any more.
pub const PLAY: usize = 0x28;
/// The block that was played last, or `NO_BLOCK` since `PLAY`.
pub const PLAYED: usize = 0x2c;

/// In dB, as the bits of an `f32`. Changes fade.
pub const GAIN: usize = 0x30;
/// 1 fades to silence.
pub const MUTED: usize = 0x34;
/// 1 while nothing is heard, as it does not play or has faded.
pub const SILENT: usize = 0x38;
/// Those that are on, of the bits below.
pub const OUTPUTS: usize = 0x3c;
/// 1 while there are headphones in the jack.
pub const HEADPHONE: usize = 0x40;

pub const EVENT_PLAYED: u32 = 1 << 0;
pub const EVENT_HEADPHONE: u32 = 1 << 1;

pub const NO_BLOCK: u32 = u32::MAX;

pub const OUTPUT_SPEAKER: u32 = 1 << 0;
pub const OUTPUT_HEADPHONE: u32 = 1 << 1;

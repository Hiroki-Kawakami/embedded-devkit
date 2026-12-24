/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Where the display is and its registers. The simulator compiles this file too,
 * so it depends on nothing.
 */

pub const ADDRESS: usize = 0x1000_5000;
/// Its source at the PLIC, which is on from the start of a frame until
/// `INTERRUPT_CLEAR` is written.
pub const INTERRUPT: usize = 2;

/// Of the screen, in pixels.
pub const WIDTH: usize = 0x00;
pub const HEIGHT: usize = 0x04;
/// `FORMAT_RGB565` or `FORMAT_BGR888`. It takes effect with `BUFFER`, as does
/// `PITCH`.
pub const FORMAT: usize = 0x08;
/// Bytes from the start of a row to that of the next.
pub const PITCH: usize = 0x0c;
/// The address of the pixels, from the next frame on.
pub const BUFFER: usize = 0x10;
/// Writing 1 starts the first frame at once, 0 turns the screen off.
pub const CONTROL: usize = 0x14;
/// The `BUFFER` of the frame that is shown, or 0 while the screen is off.
pub const SCANNING: usize = 0x18;
/// Counts the frames that started.
pub const FRAMES: usize = 0x1c;
/// Writing turns the interrupt off until the next frame.
pub const INTERRUPT_CLEAR: usize = 0x20;
/// From 0 to 100.
pub const BRIGHTNESS: usize = 0x24;

pub const FORMAT_RGB565: u32 = 0;
pub const FORMAT_BGR888: u32 = 1;

pub const FRAME_MICROSECONDS: u64 = 16_667;

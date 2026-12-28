/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Where the accelerometer and gyroscope is and its registers. The simulator
 * compiles this file too, so it depends on nothing.
 */

pub const ADDRESS: usize = 0x1000_7000;

/// Writing 1 tells that the program uses it.
pub const ENABLE: usize = 0x00;
/// Writing measures. The values stay in the registers below until the next.
pub const MEASURE: usize = 0x04;
/// Signed, X, Y and Z in words after each other: to the right, up and to the
/// front of the board. In thousandths of g.
pub const ACCELERATION: usize = 0x10;
/// The same, in tenths of a degree per second.
pub const ANGULAR_RATE: usize = 0x20;

pub const ACCELERATION_RANGE: i32 = 16_000;
pub const ANGULAR_RATE_RANGE: i32 = 20_000;

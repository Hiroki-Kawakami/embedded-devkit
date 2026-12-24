/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Where the touch panel is and its registers. The simulator compiles this file
 * too, so it depends on nothing.
 */

pub const ADDRESS: usize = 0x1000_6000;
/// Its source at the PLIC, which is on while there are samples and
/// `INTERRUPT_ENABLE` is 1.
pub const INTERRUPT: usize = 3;

/// Of the panel. It takes no touches until both are set.
pub const WIDTH: usize = 0x00;
pub const HEIGHT: usize = 0x04;
pub const INTERRUPT_ENABLE: usize = 0x08;
/// How many samples wait. Those after the oldest have no registers.
pub const SAMPLES: usize = 0x0c;
/// Writing drops the oldest sample.
pub const NEXT: usize = 0x10;
/// How many fingers the oldest sample has, 0 once they all left.
pub const COUNT: usize = 0x14;
/// For each finger of it: X, Y and what tells it from the others.
pub const FINGERS: usize = 0x20;
pub const FINGER_STRIDE: usize = 0x10;
pub const FINGER_X: usize = 0x00;
pub const FINGER_Y: usize = 0x04;
pub const FINGER_ID: usize = 0x08;

pub const MAX_FINGERS: usize = 10;

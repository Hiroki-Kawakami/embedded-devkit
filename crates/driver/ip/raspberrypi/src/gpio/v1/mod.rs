/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The second GPIO bank, of up to 48 pins, whose pads stay isolated until
 * software releases them.
 */

pub mod regs;

pub const MAX_PINS: usize = 48;

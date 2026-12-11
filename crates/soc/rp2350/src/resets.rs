/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use crate::AtomicBits;
use crate::regs::RESETS;
use crate::regs::resets::Reset;

/// Takes the blocks that `f` sets out of reset, and waits until they are.
pub fn release(f: impl FnOnce(&mut Reset)) {
    let mut blocks = Reset::default();
    f(&mut blocks);
    RESETS.reset().clear_bits(|w| *w = blocks);
    while RESETS.reset_done().read().0 & blocks.0 != blocks.0 {}
}

/// Puts the blocks that `f` sets in reset.
pub fn hold(f: impl FnOnce(&mut Reset)) {
    RESETS.reset().set_bits(f);
}

/// Whether any of the blocks that `f` sets is in reset.
pub fn is_held(f: impl FnOnce(&mut Reset)) -> bool {
    let mut blocks = Reset::default();
    f(&mut blocks);
    RESETS.reset().read().0 & blocks.0 != 0
}

/// Resets the blocks that `f` sets, and releases them.
pub fn cycle(f: impl FnOnce(&mut Reset)) {
    let mut blocks = Reset::default();
    f(&mut blocks);
    hold(|w| *w = blocks);
    release(|w| *w = blocks);
}

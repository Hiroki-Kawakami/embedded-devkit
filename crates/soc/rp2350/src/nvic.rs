/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The interrupt controller of the Cortex-M33s, of the calling core, with the
 * priorities of `interrupt`.
 */

pub(crate) use arch_armv8m::interrupt::{
    clear_pending, disable, disable_mask, enable, enable_mask, enabled, is_handling, set_pending,
};

use crate::interrupt::PRIORITIES;

/// The NVIC implements the high bits of each priority's byte.
const SHIFT: u32 = 8 - PRIORITIES.ilog2();

pub(crate) fn set_priority(irq: usize, priority: u32) {
    arch_armv8m::interrupt::set_priority(irq, (priority << SHIFT) as u8);
}

pub(crate) fn priority(irq: usize) -> u32 {
    (arch_armv8m::interrupt::priority(irq) >> SHIFT) as u32
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * mstatus.MIE, of the calling core.
 */

use core::arch::asm;

const MIE: usize = 1 << 3;

/// Whether interrupts are on, whatever the interrupt controller says about each.
#[inline(always)]
pub fn is_on() -> bool {
    let mstatus: usize;
    unsafe { asm!("csrr {}, mstatus", out(reg) mstatus, options(nomem, nostack, preserves_flags)) };
    mstatus & MIE != 0
}

#[inline(always)]
pub fn turn_off() {
    // Not `nomem`: memory accesses must not move out of what follows.
    unsafe { asm!("csrci mstatus, 8", options(nostack, preserves_flags)) };
}

/// # Safety
/// Nothing on this core may rely on interrupts being off.
#[inline(always)]
pub unsafe fn turn_on() {
    unsafe { asm!("csrsi mstatus, 8", options(nostack, preserves_flags)) };
}

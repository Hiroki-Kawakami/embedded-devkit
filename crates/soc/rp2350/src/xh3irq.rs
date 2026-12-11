/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Hazard3's interrupt controller, Xh3irq, of the calling core, with the
 * priorities of `interrupt` (RP2350 datasheet, chapter 3.8.6.1).
 */

use core::arch::asm;

use devkit_core::code;

use crate::interrupt::PRIORITIES;

/// Each access to an array selects a window of 16 bits with the low bits that
/// it writes, and has that window in its high bits. `$op` sets or clears
/// `$bits` of the window.
macro_rules! array {
    ($op:literal, $csr:literal, $index:expr, $bits:expr) => {
        unsafe {
            asm!(
                concat!($op, " ", $csr, ", {}"),
                in(reg) ($index) as u32 | ($bits) << 16,
                options(nostack, preserves_flags),
            )
        }
    };
}

macro_rules! window {
    ($csr:literal, $index:expr) => {{
        let window: u32;
        unsafe {
            asm!(
                concat!("csrrs {}, ", $csr, ", {}"),
                lateout(reg) window,
                in(reg) ($index) as u32,
                options(nostack, preserves_flags),
            )
        };
        window >> 16
    }};
}

fn bit_of(irq: usize) -> (usize, u32) {
    (irq / 16, 1 << (irq % 16))
}

/// # Safety
/// It must have a handler.
pub(crate) unsafe fn enable(irq: usize) {
    let (index, bit) = bit_of(irq);
    array!("csrs", "0xbe0", index, bit);
}

pub(crate) fn disable(irq: usize) {
    let (index, bit) = bit_of(irq);
    array!("csrc", "0xbe0", index, bit);
}

/// Makes `irq` happen once, as soon as it is enabled.
#[code(kernel)]
pub(crate) fn set_pending(irq: usize) {
    let (index, bit) = bit_of(irq);
    array!("csrs", "0xbe2", index, bit);
}

/// Only what `set_pending` did: the rest is pending for as long as the
/// peripheral asks.
pub(crate) fn clear_pending(irq: usize) {
    let (index, bit) = bit_of(irq);
    array!("csrc", "0xbe2", index, bit);
}

/// In hardware, higher numbers are higher. A write of the whole window would
/// race with handlers that preempt this, so it clears the field, which only
/// lowers it, and then sets the bits of the new one.
pub(crate) fn set_priority(irq: usize, priority: u32) {
    let shift = irq % 4 * 4;
    array!("csrc", "0xbe3", irq / 4, 0xf << shift);
    array!("csrs", "0xbe3", irq / 4, (PRIORITIES - 1 - priority) << shift);
}

pub(crate) fn priority(irq: usize) -> u32 {
    PRIORITIES - 1 - (window!("0xbe3", irq / 4) >> (irq % 4 * 4) & 0xf)
}

/// A bit for each interrupt enabled on this core, of interrupts `32 * n` to
/// `32 * n + 31`.
pub(crate) fn enabled(n: usize) -> u32 {
    window!("0xbe0", 2 * n) | window!("0xbe0", 2 * n + 1) << 16
}

/// Enables those of `mask`, of interrupts `32 * n` on.
///
/// # Safety
/// They must have handlers.
pub(crate) unsafe fn enable_mask(n: usize, mask: u32) {
    array!("csrs", "0xbe0", 2 * n, mask & 0xffff);
    array!("csrs", "0xbe0", 2 * n + 1, mask >> 16);
}

/// Disables those of `mask`, of interrupts `32 * n` on.
pub(crate) fn disable_mask(n: usize, mask: u32) {
    array!("csrc", "0xbe0", 2 * n, mask & 0xffff);
    array!("csrc", "0xbe0", 2 * n + 1, mask >> 16);
}

pub(crate) fn is_handling() -> bool {
    arch_rv32imac::thread::is_handling()
}

/// The interrupt to handle next, which then preempts only those of higher
/// priorities, until `restore`.
#[inline(always)]
pub(crate) fn next() -> Option<usize> {
    let next: i32;
    unsafe { asm!("csrrsi {}, 0xbe4, 1", out(reg) next, options(nostack, preserves_flags)) };
    (next >= 0).then_some((next >> 2) as usize & 0x1ff)
}

/// What `restore` puts back. Taken as the handler of the external interrupt
/// starts, with interrupts off.
#[inline(always)]
pub(crate) fn context() -> usize {
    let context: usize;
    unsafe { asm!("csrr {}, 0xbe5", out(reg) context, options(nomem, nostack, preserves_flags)) };
    context
}

/// With interrupts off, before the handler of the external interrupt returns.
#[inline(always)]
pub(crate) fn restore(context: usize) {
    unsafe { asm!("csrw 0xbe5, {}", in(reg) context, options(nostack, preserves_flags)) };
}

/// Lets the external interrupt into the core, whose controller has its own
/// enables. Once on each core.
pub(crate) fn init_core() {
    const MIE_MEIE: usize = 1 << 11;
    unsafe { asm!("csrs mie, {}", in(reg) MIE_MEIE, options(nostack, preserves_flags)) };
}

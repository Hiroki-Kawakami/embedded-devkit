/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * PRIMASK and the NVIC, of the calling core.
 */

use core::arch::asm;

use devkit_core::code;
use devkit_core::reg::{RW, Reg};

/// How many interrupts the NVIC can have.
pub const COUNT: usize = 32;

const ISER: Reg<u32, RW> = unsafe { Reg::new(0xe000_e100) };
const ICER: Reg<u32, RW> = unsafe { Reg::new(0xe000_e180) };
const ISPR: Reg<u32, RW> = unsafe { Reg::new(0xe000_e200) };
const ICPR: Reg<u32, RW> = unsafe { Reg::new(0xe000_e280) };
const IPR: usize = 0xe000_e400;
const VTOR: Reg<usize, RW> = unsafe { Reg::new(0xe000_ed08) };

const FIRST_EXCEPTION: usize = 16;

/// Whether interrupts are on, whatever the NVIC says about each.
#[inline(always)]
pub fn is_on() -> bool {
    let primask: u32;
    unsafe { asm!("mrs {}, PRIMASK", out(reg) primask, options(nomem, nostack, preserves_flags)) };
    primask & 1 == 0
}

#[inline(always)]
pub fn turn_off() {
    // Not `nomem`: memory accesses must not move out of what follows.
    unsafe { asm!("cpsid i", options(nostack, preserves_flags)) };
}

/// # Safety
/// Nothing on this core may rely on interrupts being off.
#[inline(always)]
pub unsafe fn turn_on() {
    unsafe { asm!("cpsie i", options(nostack, preserves_flags)) };
}

/// The interrupt being handled, unless it is an exception or none.
#[inline(always)]
pub fn current() -> Option<usize> {
    ipsr().checked_sub(FIRST_EXCEPTION)
}

/// Whether an interrupt or exception is being handled.
#[inline(always)]
pub fn is_handling() -> bool {
    ipsr() != 0
}

#[inline(always)]
fn ipsr() -> usize {
    let ipsr: usize;
    unsafe { asm!("mrs {}, IPSR", out(reg) ipsr, options(nomem, nostack, preserves_flags)) };
    ipsr & 0x3f
}

/// The address of the vector table, for another core to use, too.
pub fn vector_table() -> usize {
    VTOR.read()
}

/// # Safety
/// `irq` must have a handler.
pub unsafe fn enable(irq: usize) {
    ISER.write_value(bit(irq));
}

/// The handler does not start on this core after this.
pub fn disable(irq: usize) {
    ICER.write_value(bit(irq));
    unsafe { asm!("dsb", "isb", options(nostack, preserves_flags)) };
}

/// Makes `irq` happen, as soon as it is enabled.
#[code(kernel)]
pub fn set_pending(irq: usize) {
    ISPR.write_value(bit(irq));
}

pub fn clear_pending(irq: usize) {
    ICPR.write_value(bit(irq));
}

/// 0, the default, to 3. An interrupt preempts the handlers of higher numbers.
pub fn set_priority(irq: usize, priority: u32) {
    assert!(irq < COUNT && priority < 4);
    // Only accessible as words.
    let register = unsafe { Reg::<u32, RW>::new(IPR + irq / 4 * 4) };
    let shift = irq % 4 * 8 + 6;
    devkit_core::sync::critical(|| register.modify(|w| *w = *w & !(3 << shift) | priority << shift));
}

fn bit(irq: usize) -> u32 {
    assert!(irq < COUNT);
    1 << irq
}

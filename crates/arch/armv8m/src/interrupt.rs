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
pub const MAX: usize = 480;

const ISER: usize = 0xe000_e100;
const ICER: usize = 0xe000_e180;
const ISPR: usize = 0xe000_e200;
const ICPR: usize = 0xe000_e280;
const IPR: usize = 0xe000_e400;
const VTOR: Reg<usize, RW> = unsafe { Reg::new(0xe000_ed08) };

const FIRST_EXCEPTION: usize = 16;
/// Priorities are in the upper bits of their byte, of which an NVIC has at
/// least these.
const PRIORITY_SHIFT: u32 = 6;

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
    ipsr & 0x1ff
}

/// The address of the vector table, for another core to use, too.
pub fn vector_table() -> usize {
    VTOR.read()
}

/// Makes this core use a copy of the vector table in `ram`, from which it can
/// take interrupts while the flash cannot be read. Before interrupts are on.
///
/// # Safety
/// `ram` must be aligned to 512 bytes and not be used otherwise.
pub unsafe fn move_vectors_to_ram(ram: &'static mut [usize]) {
    unsafe extern "C" {
        static __vector_table: u8;
        static __evector_table: u8;
    }
    let start = &raw const __vector_table;
    let len = ((&raw const __evector_table).addr() - start.addr()) / size_of::<usize>();
    assert!(ram.len() >= len && ram.as_ptr().addr().is_multiple_of(512));
    unsafe {
        ram.as_mut_ptr().copy_from_nonoverlapping(start.cast(), len);
        VTOR.write_value(ram.as_ptr().addr());
        asm!("dsb", "isb", options(nostack, preserves_flags));
    }
}

/// # Safety
/// `irq` must have a handler.
pub unsafe fn enable(irq: usize) {
    word(ISER, irq).write_value(bit(irq));
}

/// The handler does not start on this core after this.
pub fn disable(irq: usize) {
    word(ICER, irq).write_value(bit(irq));
    unsafe { asm!("dsb", "isb", options(nostack, preserves_flags)) };
}

/// Makes `irq` happen, as soon as it is enabled.
#[code(kernel)]
pub fn set_pending(irq: usize) {
    word(ISPR, irq).write_value(bit(irq));
}

pub fn clear_pending(irq: usize) {
    word(ICPR, irq).write_value(bit(irq));
}

/// 0, the default, to 3. An interrupt preempts the handlers of higher numbers.
pub fn set_priority(irq: usize, priority: u32) {
    assert!(irq < MAX && priority < 4);
    let register = unsafe { Reg::<u8, RW>::new(IPR + irq) };
    register.write_value((priority << PRIORITY_SHIFT) as u8);
}

pub fn priority(irq: usize) -> u32 {
    assert!(irq < MAX);
    let register = unsafe { Reg::<u8, RW>::new(IPR + irq) };
    (register.read() >> PRIORITY_SHIFT) as u32
}

/// A bit for each interrupt enabled on this core, of interrupts `32 * n` to
/// `32 * n + 31`.
pub fn enabled(n: usize) -> u32 {
    word(ISER, 32 * n).read()
}

/// Enables those of `mask`, of interrupts `32 * n` on.
///
/// # Safety
/// They must have handlers.
pub unsafe fn enable_mask(n: usize, mask: u32) {
    word(ISER, 32 * n).write_value(mask);
}

/// Disables those of `mask`, of interrupts `32 * n` on.
pub fn disable_mask(n: usize, mask: u32) {
    word(ICER, 32 * n).write_value(mask);
    unsafe { asm!("dsb", "isb", options(nostack, preserves_flags)) };
}

#[inline(always)]
fn word(base: usize, irq: usize) -> Reg<u32, RW> {
    assert!(irq < MAX);
    unsafe { Reg::new(base + irq / 32 * 4) }
}

#[inline(always)]
fn bit(irq: usize) -> u32 {
    1 << (irq % 32)
}

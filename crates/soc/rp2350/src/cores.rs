/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Starting core 1 (RP2350 datasheet, chapter 5), and interrupting the other core
 * with a doorbell of SIO.
 */

use core::arch::asm;
use core::ops::Range;
use core::ptr::null_mut;

use devkit_core::code;
use driver_raspberrypi::fifo::Fifo;

use crate::arch::{interrupt, thread};
use crate::interrupt::{Interrupt, Irq, LOWEST_PRIORITY, enable_here_too};
use crate::regs::{PSM, SIO};
use crate::{AliasBits, time};

const FIFO: Fifo = unsafe { Fifo::new(0xd000_0000) };
const BELL: u32 = 1;

struct Start {
    interrupt_stack: Range<usize>,
    entry: extern "C" fn() -> !,
}

static mut START: Option<Start> = None;

/// Only on core 1.
fn started_with() -> &'static Start {
    unsafe { (&raw const START).as_ref() }.and_then(Option::as_ref).unwrap()
}

#[inline(always)]
pub(crate) fn core() -> usize {
    SIO.cpuid().read() as usize
}

/// Orders the writes before it to memory before those after it to SIO.
#[inline(always)]
fn barrier() {
    #[cfg(devkit_arch = "armv8m")]
    unsafe {
        asm!("dmb", options(nostack, preserves_flags))
    };
    #[cfg(devkit_arch = "rv32imac")]
    unsafe {
        asm!("fence", options(nostack, preserves_flags))
    };
}

/// Called once, on core 0.
///
/// # Safety
/// As for `Platform::start_core`.
pub(crate) unsafe fn start_core1(interrupt_stack: Range<usize>, entry: extern "C" fn() -> !) {
    let bell = unsafe { Interrupt::new(Irq::SioBell, None, handler, null_mut()) }.unwrap();
    bell.set_priority(LOWEST_PRIORITY);
    bell.enable();
    core::mem::forget(bell);

    let stack_end = interrupt_stack.end;
    unsafe { (&raw mut START).write(Some(Start { interrupt_stack, entry })) };
    barrier();

    // Puts it back into the bootrom, whatever it runs.
    PSM.frce_off().set_bits(|w| w.set_proc1(true));
    while !PSM.frce_off().read().proc1() {}
    PSM.frce_off().clear_bits(|w| w.set_proc1(true));

    #[cfg(devkit_arch = "armv8m")]
    let (vectors, entry) = (interrupt::vector_table(), arch_armv8m::start_core_entry());
    #[cfg(devkit_arch = "rv32imac")]
    let (vectors, entry) = {
        let mtvec: usize;
        unsafe { asm!("csrr {}, mtvec", out(reg) mtvec, options(nomem, nostack, preserves_flags)) };
        (mtvec, __devkit_start_secondary as extern "C" fn() -> ! as usize)
    };
    unsafe { soc_rp2::launch_core1(FIFO, vectors, stack_end, entry) };
}

#[unsafe(no_mangle)]
extern "C" fn __devkit_start_secondary() -> ! {
    interrupt::turn_off();
    crate::sync::init_core();
    let start = started_with();
    #[cfg(devkit_arch = "armv8m")]
    unsafe {
        thread::guard_interrupt_stack(start.interrupt_stack.start);
        thread::init();
    }
    #[cfg(devkit_arch = "rv32imac")]
    unsafe {
        crate::interrupt::init_core();
        crate::pmp::init_core();
        thread::init(start.interrupt_stack.clone());
    }
    time::init_alarm(1);
    unsafe { enable_here_too(Irq::SioBell, LOWEST_PRIORITY) };
    (start.entry)()
}

/// See `Platform::leave_interrupt_stack`.
///
/// # Safety
/// As for that.
pub(crate) unsafe fn leave_interrupt_stack(stack_end: usize, entry: extern "C" fn(*mut ()) -> !) -> ! {
    #[cfg(devkit_arch = "armv8m")]
    unsafe {
        thread::leave_interrupt_stack(started_with().interrupt_stack.end, stack_end, entry)
    }
    #[cfg(devkit_arch = "rv32imac")]
    unsafe {
        thread::leave_interrupt_stack(stack_end, entry)
    }
}

#[code(kernel)]
unsafe fn handler(_: *mut ()) {
    // Before `interrupted`, or it may miss what it is interrupted for next.
    SIO.doorbell_in_clr().write(|w| w.set_doorbell_in_clr(BELL));
    devkit_core::platform::interrupted();
}

#[inline(always)]
pub(crate) fn interrupt_other() {
    barrier();
    SIO.doorbell_out_set().write(|w| w.set_doorbell_out_set(BELL));
}

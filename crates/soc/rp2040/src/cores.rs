/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Starting core 1 (RP2040 datasheet, 2.8.2), and interrupting the other core
 * through the FIFOs, whose contents mean nothing.
 */

use core::arch::asm;
use core::ops::Range;
use core::ptr::null_mut;

use arch_armv6m::{interrupt, thread};
use devkit_core::code;
use driver_raspberrypi::fifo::Fifo;

use crate::interrupt::{Interrupt, Irq, LOWEST_PRIORITY};
use crate::regs::{PSM, SIO};
use crate::{AliasBits, time};

const IRQS: [Irq; 2] = [Irq::SioProc0, Irq::SioProc1];
const FIFO: Fifo = unsafe { Fifo::new(0xd000_0000) };

struct Start {
    interrupt_stack: Range<usize>,
    entry: extern "C" fn() -> !,
}

static mut START: Option<Start> = None;

/// Only on core 1.
fn started_with() -> &'static Start {
    unsafe { (&raw const START).as_ref() }.and_then(Option::as_ref).unwrap()
}

pub(crate) fn core() -> usize {
    SIO.cpuid().read() as usize
}

/// Called once, on core 0, before anything else uses its FIFO.
///
/// # Safety
/// As for `Platform::start_core`.
pub(crate) unsafe fn start_core1(interrupt_stack: Range<usize>, entry: extern "C" fn() -> !) {
    let stack_end = interrupt_stack.end;
    unsafe { (&raw mut START).write(Some(Start { interrupt_stack, entry })) };
    unsafe { asm!("dmb", options(nostack, preserves_flags)) };

    // Puts it back into the bootrom, whatever it runs.
    PSM.frce_off().set_bits(|w| w.set_proc1(true));
    while !PSM.frce_off().read().proc1() {}
    PSM.frce_off().clear_bits(|w| w.set_proc1(true));

    unsafe { soc_rp2::launch_core1(FIFO, interrupt::vector_table(), stack_end, main1 as *const () as usize) };
    // Only now, as the interrupt handler would have taken the answers.
    init_interrupt(0);
}

extern "C" fn main1() -> ! {
    interrupt::turn_off();
    let start = started_with();
    unsafe { thread::init(start.interrupt_stack.start) };
    time::init_alarm(1);
    init_interrupt(1);
    (start.entry)()
}

/// See `Platform::leave_interrupt_stack`.
///
/// # Safety
/// As for that.
pub(crate) unsafe fn leave_interrupt_stack(stack_end: usize, entry: extern "C" fn(*mut ()) -> !) -> ! {
    unsafe { thread::leave_interrupt_stack(started_with().interrupt_stack.end, stack_end, entry) }
}

/// For the calling core, which is `core`.
fn init_interrupt(core: usize) {
    let interrupt = unsafe { Interrupt::new(IRQS[core], None, handler, null_mut()) }.unwrap();
    interrupt.set_priority(LOWEST_PRIORITY);
    interrupt.enable();
    core::mem::forget(interrupt);
}

#[code(kernel)]
unsafe fn handler(_: *mut ()) {
    // Before `interrupted`, or it may miss what it is interrupted for next.
    FIFO.drain();
    FIFO.clear_errors();
    devkit_core::platform::interrupted();
}

#[inline(always)]
pub(crate) fn interrupt_other() {
    unsafe { asm!("dmb", options(nostack, preserves_flags)) };
    // If it is full, the other core is yet to be interrupted.
    FIFO.try_push(0);
}

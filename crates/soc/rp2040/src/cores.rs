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

use crate::interrupt::{Interrupt, Irq};
use crate::regs::{PSM, SIO};
use crate::{AtomicBits, time};

const IRQS: [Irq; 2] = [Irq::SioProc0, Irq::SioProc1];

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

fn drain() {
    while SIO.fifo_st().read().vld() {
        SIO.fifo_rd().read();
    }
}

fn send_event() {
    unsafe { asm!("sev", options(nostack, preserves_flags)) };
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

    // It answers each word with the same, and waits for the first again if it
    // did not expect one.
    let words = [0, 0, 1, interrupt::vector_table(), stack_end, main1 as *const () as usize];
    let mut next = 0;
    while next < words.len() {
        let word = words[next] as u32;
        if word == 0 {
            drain();
            send_event();
        }
        while !SIO.fifo_st().read().rdy() {}
        SIO.fifo_wr().write_value(word);
        send_event();
        while !SIO.fifo_st().read().vld() {}
        next = if SIO.fifo_rd().read() == word { next + 1 } else { 0 };
    }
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
    interrupt.set_priority(3);
    interrupt.enable();
    core::mem::forget(interrupt);
}

#[code(kernel)]
unsafe fn handler(_: *mut ()) {
    // Before `interrupted`, or it may miss what it is interrupted for next.
    drain();
    // Clears the errors, which interrupt as well.
    SIO.fifo_st().write(|w| {
        w.set_wof(true);
        w.set_roe(true);
    });
    devkit_core::platform::interrupted();
}

#[inline(always)]
pub(crate) fn interrupt_other() {
    unsafe { asm!("dmb", options(nostack, preserves_flags)) };
    // If it is full, the other core is yet to be interrupted.
    if SIO.fifo_st().read().rdy() {
        SIO.fifo_wr().write_value(0);
    }
}

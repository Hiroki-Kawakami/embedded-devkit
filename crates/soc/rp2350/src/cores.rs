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

use arch_armv8m::{interrupt, thread};
use devkit_core::code;

use crate::interrupt::{Interrupt, Irq, enable_here_too};
use crate::regs::{PSM, SIO};
use crate::{AtomicBits, time};

const BELL: u32 = 1;
const BELL_PRIORITY: u32 = 3;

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

fn drain() {
    while SIO.fifo_st().read().vld() {
        SIO.fifo_rd().read();
    }
}

fn send_event() {
    unsafe { asm!("sev", options(nostack, preserves_flags)) };
}

/// Called once, on core 0.
///
/// # Safety
/// As for `Platform::start_core`.
pub(crate) unsafe fn start_core1(interrupt_stack: Range<usize>, entry: extern "C" fn() -> !) {
    let bell = unsafe { Interrupt::new(Irq::SioBell, None, handler, null_mut()) }.unwrap();
    bell.set_priority(BELL_PRIORITY);
    bell.enable();
    core::mem::forget(bell);

    let stack_end = interrupt_stack.end;
    unsafe { (&raw mut START).write(Some(Start { interrupt_stack, entry })) };
    unsafe { asm!("dmb", options(nostack, preserves_flags)) };

    // Puts it back into the bootrom, whatever it runs.
    PSM.frce_off().set_bits(|w| w.set_proc1(true));
    while !PSM.frce_off().read().proc1() {}
    PSM.frce_off().clear_bits(|w| w.set_proc1(true));

    // It answers each word with the same, and waits for the first again if it
    // did not expect one.
    let words = [0, 0, 1, interrupt::vector_table(), stack_end, arch_armv8m::start_core_entry()];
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
}

#[unsafe(no_mangle)]
extern "C" fn __devkit_start_secondary() -> ! {
    interrupt::turn_off();
    let start = started_with();
    unsafe {
        thread::guard_interrupt_stack(start.interrupt_stack.start);
        thread::init();
    }
    time::init_alarm(1);
    unsafe { enable_here_too(Irq::SioBell, BELL_PRIORITY) };
    (start.entry)()
}

/// See `Platform::leave_interrupt_stack`.
///
/// # Safety
/// As for that.
pub(crate) unsafe fn leave_interrupt_stack(stack_end: usize, entry: extern "C" fn(*mut ()) -> !) -> ! {
    unsafe { thread::leave_interrupt_stack(started_with().interrupt_stack.end, stack_end, entry) }
}

#[code(kernel)]
unsafe fn handler(_: *mut ()) {
    // Before `interrupted`, or it may miss what it is interrupted for next.
    SIO.doorbell_in_clr().write(|w| w.set_doorbell_in_clr(BELL));
    devkit_core::platform::interrupted();
}

#[inline(always)]
pub(crate) fn interrupt_other() {
    unsafe { asm!("dmb", options(nostack, preserves_flags)) };
    SIO.doorbell_out_set().write(|w| w.set_doorbell_out_set(BELL));
}

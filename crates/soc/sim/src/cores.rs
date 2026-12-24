/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Starting core 1, and the software interrupt of each core, by which it
 * switches threads and the other core interrupts it.
 */

use core::arch::{asm, global_asm};
use core::ops::Range;
use core::sync::atomic::{AtomicBool, Ordering};

use devkit::code;

use crate::{platform, regs};

pub(crate) const CORES: usize = 2;

struct Start {
    interrupt_stack: Range<usize>,
    entry: extern "C" fn() -> !,
}

static mut START: Option<Start> = None;
/// Where the stack of core 1 starts, for its entry in assembly.
#[unsafe(no_mangle)]
static mut __devkit_core1_sp: usize = 0;

/// Whether the software interrupt of each core is from the other one.
static INTERRUPTED: [AtomicBool; CORES] = [const { AtomicBool::new(false) }; CORES];

/// Only on core 1.
fn started_with() -> &'static Start {
    unsafe { (&raw const START).as_ref() }.and_then(Option::as_ref).unwrap()
}

#[inline(always)]
pub(crate) fn core() -> usize {
    let id: usize;
    unsafe { asm!("csrr {}, mhartid", out(reg) id, options(nomem, nostack, preserves_flags)) };
    id
}

/// Orders the writes before it to memory before those after it to devices.
#[inline(always)]
pub(crate) fn barrier() {
    unsafe { asm!("fence", options(nostack, preserves_flags)) };
}

unsafe extern "C" {
    fn __devkit_core1_entry();
}

global_asm!(
    ".section .text.__devkit_core1_entry, \"ax\"",
    ".global __devkit_core1_entry",
    ".p2align 2",
    "__devkit_core1_entry:",
    "la t0, __devkit_core1_sp",
    "lw sp, 0(t0)",
    "call {main1}",
    "unimp",
    main1 = sym main1,
);

/// Called once, on core 0.
///
/// # Safety
/// As for `Platform::start_core`.
pub(crate) unsafe fn start_core1(interrupt_stack: Range<usize>, entry: extern "C" fn() -> !) {
    unsafe {
        (&raw mut __devkit_core1_sp).write(interrupt_stack.end);
        (&raw mut START).write(Some(Start { interrupt_stack, entry }));
    }
    barrier();
    regs::start(1).write_value(__devkit_core1_entry as *const () as u32);
}

extern "C" fn main1() -> ! {
    let start = started_with();
    unsafe { platform::init_core(start.interrupt_stack.clone()) };
    (start.entry)()
}

#[code(kernel)]
pub(crate) fn interrupt(core: usize) {
    INTERRUPTED[core].store(true, Ordering::Release);
    barrier();
    regs::msip(core).write_value(1);
}

/// Makes the calling core trap, at the end of which the arch switches threads.
#[code(kernel)]
pub(crate) fn interrupt_self() {
    regs::msip(core()).write_value(1);
}

#[code(kernel)]
pub(crate) fn handle_software_interrupt() {
    let core = core();
    // Before the flag, or it may miss what it is interrupted for next.
    regs::msip(core).write_value(0);
    barrier();
    if INTERRUPTED[core].swap(false, Ordering::Acquire) {
        devkit::platform::interrupted();
    }
}

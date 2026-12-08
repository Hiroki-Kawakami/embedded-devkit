/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Starting core 1, which waits in the boot ROM for an address to jump to, and
 * interrupting the cores through the interrupts from the CPU.
 */

use core::arch::{asm, global_asm};
use core::ops::Range;
use core::sync::atomic::{AtomicBool, Ordering};

use arch_rv32imafc::thread;
use devkit_core::code;

use crate::interrupt::Source;
use crate::regs::{HP_SYS_CLKRST, HP_SYSTEM, PMU};
use crate::{platform, rom};

pub(crate) const CORES: usize = 2;
/// What the boot ROM's stall code for a core is when it runs.
const RUN: u32 = 0xff;

/// The interrupt from the CPU that each core is interrupted by, for `interrupted`.
pub(crate) const INTERRUPTED: [usize; CORES] = [2, 3];
pub(crate) const INTERRUPTED_SOURCES: [Source; CORES] = [Source::FromCpuIntr2, Source::FromCpuIntr3];

struct Start {
    interrupt_stack: Range<usize>,
    entry: extern "C" fn() -> !,
}

static mut START: Option<Start> = None;
/// Set by core 1 once it no longer uses the boot ROM's stack.
static ENTERED: AtomicBool = AtomicBool::new(false);
/// Where core 1 starts, for its entry in assembly.
#[unsafe(no_mangle)]
static mut __devkit_core1_sp: usize = 0;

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

unsafe extern "C" {
    fn __devkit_core1_entry();
}

// In RAM, and in assembly: it switches from the boot ROM's stack.
global_asm!(
    ".section .code.ram.__devkit_core1_entry, \"ax\"",
    ".global __devkit_core1_entry",
    ".p2align 2",
    "__devkit_core1_entry:",
    "csrci mstatus, 8",
    "la t0, __devkit_core1_sp",
    "lw sp, 0(t0)",
    "call {main1}",
    "unimp",
    main1 = sym main1,
);

/// Called once, on core 0. Returns once core 1 runs on `interrupt_stack`.
///
/// # Safety
/// As for `Platform::start_core`.
pub(crate) unsafe fn start_core1(interrupt_stack: Range<usize>, entry: extern "C" fn() -> !) {
    unsafe {
        (&raw mut __devkit_core1_sp).write(interrupt_stack.end);
        (&raw mut START).write(Some(Start { interrupt_stack, entry }));
    }
    // The boot ROM only reads the address as the core leaves its reset. The
    // download mode has already started the core, so it is reset again.
    unsafe { rom::ets_set_appcpu_boot_addr(__devkit_core1_entry as *const () as u32) };
    HP_SYS_CLKRST.hp_rst_en0().modify(|w| w.set_reg_rst_en_core1_global(true));
    PMU.cpu_sw_stall().modify(|w| w.set_hpcore1_sw_stall_code(RUN));
    while HP_SYSTEM.cpu_corestalled_st().read().reg_core1_corestalled_st() {}
    HP_SYS_CLKRST.soc_clk_ctrl0().modify(|w| w.set_reg_core1_cpu_clk_en(true));
    HP_SYS_CLKRST.hp_rst_en0().modify(|w| w.set_reg_rst_en_core1_global(false));
    while !ENTERED.load(Ordering::Acquire) {
        core::hint::spin_loop();
    }
    // Or a reset of the chip from USB makes core 1 run it again, with the boot
    // ROM's trap handler, which reports an illegal instruction.
    unsafe { rom::ets_set_appcpu_boot_addr(0) };
    platform::add_rom_startup_heap();
}

extern "C" fn main1() -> ! {
    ENTERED.store(true, Ordering::Release);
    let start = started_with();
    unsafe { thread::init(start.interrupt_stack.clone()) };
    crate::interrupt::init();
    platform::init_core();
    (start.entry)()
}

/// See `Platform::leave_interrupt_stack`.
///
/// # Safety
/// As for that.
pub(crate) unsafe fn leave_interrupt_stack(stack_end: usize, entry: extern "C" fn(*mut ()) -> !) -> ! {
    unsafe { thread::leave_interrupt_stack(stack_end, entry) }
}

/// Interrupts `core` with the interrupt from the CPU that `interrupted` handles.
#[code(kernel)]
pub(crate) fn interrupt(core: usize) {
    HP_SYSTEM.cpu_int_from_cpu(INTERRUPTED[core]).write(|w| w.set_cpu_int_from_cpu(true));
}

#[code(kernel)]
pub(crate) unsafe fn interrupted(_: *mut ()) {
    // Before `interrupted`, or it may miss what it is interrupted for next.
    HP_SYSTEM.cpu_int_from_cpu(INTERRUPTED[core()]).write(|w| w.set_cpu_int_from_cpu(false));
    devkit_core::platform::interrupted();
}

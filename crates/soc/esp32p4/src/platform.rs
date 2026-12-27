/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::cell::UnsafeCell;
use core::fmt::Display;
use core::ops::Range;
use core::ptr;

use arch::{interrupt, thread};
use devkit::code;
use devkit::heap::{self, Caps, HeapRegion};
use devkit::platform::Platform;
use devkit_config::target;

use crate::cache;
use crate::cores::{self, CORES, INTERRUPTED_SOURCES, core};
use crate::interrupt::{Source, keep, route_here};
use crate::regs::{ASSIST_DEBUG, HP_SYS_CLKRST, HP_SYSTEM};
use crate::rom;
use crate::sync;
use crate::time::SYSTIMER;

struct Esp32p4;

devkit::platform!(Esp32p4);

/// The interrupt from the CPU that switches threads on each core.
const SWITCH: [usize; CORES] = [0, 1];
const SWITCH_SOURCES: [Source; CORES] = [Source::FromCpuIntr0, Source::FromCpuIntr1];
/// The comparator of the SYSTIMER for the alarm of each core.
const ALARM_SOURCES: [Source; CORES] = [Source::SystimerTarget0, Source::SystimerTarget1];

/// Not atomic, as each core only accesses its own, with interrupts off.
struct Current([UnsafeCell<*mut ()>; CORES]);

unsafe impl Sync for Current {}

static CURRENT: Current = Current([const { UnsafeCell::new(ptr::null_mut()) }; CORES]);

impl Current {
    /// Keeps the caller from moving to the other core.
    fn with<R>(&self, f: impl FnOnce(&mut *mut ()) -> R) -> R {
        let on = interrupt::is_on();
        interrupt::turn_off();
        let out = f(unsafe { &mut *self.0[core()].get() });
        if on {
            unsafe { interrupt::turn_on() };
        }
        out
    }
}

unsafe impl Platform for Esp32p4 {
    fn critical_enter() -> bool {
        sync::critical_enter()
    }

    fn critical_try_enter() -> Option<bool> {
        sync::critical_try_enter()
    }

    unsafe fn critical_exit(restore: bool) {
        unsafe { sync::critical_exit(restore) };
    }

    fn can_wait() -> bool {
        interrupt::is_on() && !thread::is_handling()
    }

    fn now() -> u64 {
        SYSTIMER.now()
    }

    fn turn_off_interrupts() {
        interrupt::turn_off();
    }

    fn reset() -> ! {
        interrupt::turn_off();
        unsafe { rom::software_reset() };
        loop {
            core::hint::spin_loop();
        }
    }

    fn hold_interrupts() -> usize {
        crate::interrupt::hold()
    }

    unsafe fn release_interrupts(held: usize) {
        unsafe { crate::interrupt::release(held) }
    }

    fn core() -> usize {
        core()
    }

    fn current() -> *mut () {
        CURRENT.with(|current| *current)
    }

    unsafe fn set_current(new: *mut ()) {
        CURRENT.with(|current| *current = new);
    }

    fn request_switch() {
        thread::request_switch();
        HP_SYSTEM.cpu_int_from_cpu(SWITCH[core()]).write(|w| w.set_cpu_int_from_cpu(true));
    }

    fn set_alarm(time: u64) {
        SYSTIMER.set_alarm(core(), time);
    }

    fn interrupt_core(core: usize) {
        cores::interrupt(core);
    }

    fn idle() {
        thread::idle();
    }

    fn main_stack() -> Range<usize> {
        (&raw const _heap_end).addr()..(&raw const _stack_start).addr()
    }

    unsafe fn start() -> Range<usize> {
        let stack = (&raw const _stack_start).addr()..(&raw const _interrupt_stack_start).addr();
        HP_SYS_CLKRST.soc_clk_ctrl0().modify(|w| w.set_reg_busmon_cpu_clk_en(true));
        ASSIST_DEBUG.clock_gate().write(|w| w.set_clk_en(true));
        unsafe {
            for core in 0..CORES {
                keep(SWITCH_SOURCES[core], end_switch_request);
                keep(ALARM_SOURCES[core], alarm);
                keep(INTERRUPTED_SOURCES[core], cores::interrupted);
            }
            keep(Source::AssistDebug, stack_overflow);
            thread::init(stack.clone());
        }
        init_core();
        stack
    }

    unsafe fn start_core(_core: usize, interrupt_stack: Range<usize>, entry: extern "C" fn() -> !) {
        unsafe { cores::start_core1(interrupt_stack, entry) };
    }

    unsafe fn leave_interrupt_stack(stack_end: usize, entry: extern "C" fn(*mut ()) -> !) -> ! {
        unsafe { cores::leave_interrupt_stack(stack_end, entry) }
    }

    fn switch_frame() -> usize {
        thread::SWITCH_FRAME
    }

    unsafe fn init_context(stack_end: usize, entry: extern "C" fn(*mut ()) -> !, arg: *mut ()) -> usize {
        unsafe { thread::init_context(stack_end, entry, arg) }
    }

    unsafe fn guard_stack(start: usize) {
        unsafe { thread::guard_stack(start) };
    }

    fn with_registers(report: &mut dyn FnMut(usize, &dyn Display)) {
        thread::with_registers(report);
    }

    fn cache_writeback(start: usize, len: usize) {
        cache::writeback(start, len);
    }

    unsafe fn cache_invalidate(start: usize, len: usize) {
        unsafe { cache::invalidate(start, len) };
    }
}

/// What the kernel needs of the calling core: its interrupts, its alarm and
/// the monitor of its stack pointer.
pub(crate) fn init_core() {
    let core = core();
    SYSTIMER.init_alarm(core);
    for source in [SWITCH_SOURCES[core], ALARM_SOURCES[core], INTERRUPTED_SOURCES[core], Source::AssistDebug] {
        route_here(source);
    }
    start_stack_monitor(core);
}

/// The arch switches threads as the trap of the request ends.
#[code(kernel)]
unsafe fn end_switch_request(_: *mut ()) {
    HP_SYSTEM.cpu_int_from_cpu(SWITCH[core()]).write(|w| w.set_cpu_int_from_cpu(false));
}

#[code(kernel)]
unsafe fn alarm(_: *mut ()) {
    SYSTIMER.clear_alarm(core());
    devkit::platform::alarm();
}

/// Both cores take the source, which is for the stack of either.
unsafe fn stack_overflow(_: *mut ()) {
    if !ASSIST_DEBUG.core_intr_raw(core()).read().core_sp_spill_min_raw() {
        return;
    }
    let pc = ASSIST_DEBUG.core_sp_pc(core()).read().core_sp_pc();
    let sp = thread::interrupted_sp();
    let registers = thread::interrupted();
    devkit::platform::fault(sp, false, format_args!("stack overflow at PC {pc:08x}, SP {sp:08x}\n{registers}"));
}

/// Interrupts when the stack pointer of `core` goes below what
/// `__devkit_stack_limit` last set.
fn start_stack_monitor(core: usize) {
    // Or the PC of an overflow reads 0.
    ASSIST_DEBUG.core_rcd_en(core).modify(|w| {
        w.set_core_rcd_recorden(true);
        w.set_core_rcd_pdebugen(true);
    });
    ASSIST_DEBUG.core_sp_min(core).write(|w| w.set_core_sp_min(0));
    ASSIST_DEBUG.core_sp_max(core).write(|w| w.set_core_sp_max(u32::MAX));
    ASSIST_DEBUG.core_intr_ena(core).modify(|w| w.set_core_sp_spill_min_ena(true));
    // ENA only makes it watch; RLS also makes it interrupt.
    ASSIST_DEBUG.core_intr_rls(core).modify(|w| w.set_core_sp_spill_min_rls(true));
}

#[code(kernel)]
#[unsafe(no_mangle)]
fn __devkit_stack_limit(limit: usize) {
    let core = core();
    ASSIST_DEBUG.core_sp_min(core).write(|w| w.set_core_sp_min(limit as u32));
    ASSIST_DEBUG.core_intr_ena(core).modify(|w| w.set_core_sp_spill_min_ena(true));
}

/// Watching the stack pointer of core n: SP_SPILL_MIN_ENA of its interrupt
/// enable register, and its lowest stack pointer 0x38 after that.
const MONITOR: [usize; CORES] = [ASSIST_DEBUG.core_intr_ena(0).address(), ASSIST_DEBUG.core_intr_ena(1).address()];
const MONITOR_ENA: usize = 1 << 8;
const MONITOR_MIN: usize = 0x38;

// For the arch's traps, while they move the stack pointer: they may only change
// t0 and t2, return to t1, and `_on` takes the limit in t2.
core::arch::global_asm!(
    ".section .code.kernel.__devkit_stack_monitor, \"ax\"",
    ".global __devkit_stack_monitor_off",
    "__devkit_stack_monitor_off:",
    "csrr t0, mhartid",
    "bnez t0, 1f",
    "li t0, {core0}",
    "j 2f",
    "1:",
    "li t0, {core1}",
    "2:",
    "lw t2, 0(t0)",
    "andi t2, t2, ~{ena}",
    "sw t2, 0(t0)",
    "jr t1",
    ".global __devkit_stack_monitor_on",
    "__devkit_stack_monitor_on:",
    "csrr t0, mhartid",
    "bnez t0, 1f",
    "li t0, {core0}",
    "j 2f",
    "1:",
    "li t0, {core1}",
    "2:",
    "sw t2, {min}(t0)",
    "lw t2, 0(t0)",
    "ori t2, t2, {ena}",
    "sw t2, 0(t0)",
    "jr t1",
    core0 = const MONITOR[0],
    core1 = const MONITOR[1],
    ena = const MONITOR_ENA,
    min = const MONITOR_MIN,
);

// Those of stacks are where they start to grow down from.
unsafe extern "C" {
    static mut _heap_start: u8;
    static mut _heap_end: u8;
    static _stack_start: u8;
    static _interrupt_stack_start: u8;
}

/// The SRAM below the boot ROM's data that core 1 uses when it starts: its
/// stack, and what the boot ROM keeps while it starts the cores.
const ROM_STARTUP: Range<usize> = 0x4ff3_cfc0..target::memory::SRAM_LOW.end;

/// L2MEM goes through the L1 data cache, of lines of 64 bytes.
const L2MEM_CACHE_LINE: usize = 64;

fn add_heap(range: Range<usize>) {
    let region = HeapRegion {
        start: ptr::with_exposed_provenance_mut(range.start),
        len: range.len(),
        caps: Caps::DEFAULT | Caps::INTERNAL | Caps::DMA,
        cache_line: L2MEM_CACHE_LINE,
    };
    unsafe { heap::add_region(region) }.unwrap();
}

/// The rest of the SRAM where the program is, then the SRAM below the boot
/// ROM's data, which the bootloader used. Core 1 needs the end of that until
/// it has started.
pub(crate) fn init_heap() {
    let (start, end) = (&raw mut _heap_start, &raw mut _heap_end);
    add_heap(start.addr()..end.addr());
    let low = target::memory::SRAM_LOW;
    if target::CORES > 1 {
        add_heap(low.start..ROM_STARTUP.start);
    } else {
        add_heap(low);
    }
}

/// Once core 1 runs on its own stack.
pub(crate) fn add_rom_startup_heap() {
    add_heap(ROM_STARTUP);
}

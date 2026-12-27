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

use crate::interrupt::{Interrupt, Source};
use crate::regs::{ASSIST_DEBUG, INTPRI, PCR};
use crate::rom;
use crate::time::SYSTIMER;

struct Esp32c6;

devkit::platform!(Esp32c6);

/// Only accessed with interrupts off.
struct Current(UnsafeCell<*mut ()>);

unsafe impl Sync for Current {}

static CURRENT: Current = Current(UnsafeCell::new(ptr::null_mut()));

unsafe impl Platform for Esp32c6 {
    fn critical_enter() -> bool {
        let on = interrupt::is_on();
        interrupt::turn_off();
        on
    }

    fn critical_try_enter() -> Option<bool> {
        Some(Self::critical_enter())
    }

    unsafe fn critical_exit(restore: bool) {
        if restore {
            unsafe { interrupt::turn_on() };
        }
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
        0
    }

    fn current() -> *mut () {
        let on = Self::critical_enter();
        let current = unsafe { *CURRENT.0.get() };
        unsafe { Self::critical_exit(on) };
        current
    }

    unsafe fn set_current(new: *mut ()) {
        let on = Self::critical_enter();
        unsafe { *CURRENT.0.get() = new };
        unsafe { Self::critical_exit(on) };
    }

    fn request_switch() {
        thread::request_switch();
        INTPRI.cpu_intr_from_cpu(0).write(|w| w.set_cpu_intr_from_cpu(true));
    }

    fn set_alarm(time: u64) {
        SYSTIMER.set_alarm(0, time);
    }

    fn interrupt_core(_core: usize) {}

    fn idle() {
        thread::idle();
    }

    fn main_stack() -> Range<usize> {
        (&raw const _heap_end).addr()..(&raw const _stack_start).addr()
    }

    unsafe fn start() -> Range<usize> {
        let stack = (&raw const _stack_start).addr()..(&raw const _interrupt_stack_start).addr();
        start_stack_monitor();
        SYSTIMER.init_alarm(0);
        unsafe {
            thread::init(stack.clone());
            for (source, handler) in [
                (Source::FromCpuIntr0, end_switch_request as unsafe fn(*mut ())),
                (Source::SystimerTarget0, alarm),
                (Source::AssistDebug, stack_overflow),
            ] {
                let interrupt = Interrupt::new(source, None, handler, ptr::null_mut()).unwrap();
                interrupt.enable();
                core::mem::forget(interrupt);
            }
        }
        stack
    }

    unsafe fn start_core(_core: usize, _interrupt_stack: Range<usize>, _entry: extern "C" fn() -> !) {
        unreachable!("there is one core");
    }

    unsafe fn leave_interrupt_stack(_stack_end: usize, _entry: extern "C" fn(*mut ()) -> !) -> ! {
        unreachable!("there is one core");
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
}

/// The arch switches threads as the trap of the request ends.
#[code(kernel)]
unsafe fn end_switch_request(_: *mut ()) {
    INTPRI.cpu_intr_from_cpu(0).write(|w| w.set_cpu_intr_from_cpu(false));
}

#[code(kernel)]
unsafe fn alarm(_: *mut ()) {
    SYSTIMER.clear_alarm(0);
    devkit::platform::alarm();
}

unsafe fn stack_overflow(_: *mut ()) {
    let pc = ASSIST_DEBUG.core_0_sp_pc().read().core_0_sp_pc();
    let sp = thread::interrupted_sp();
    let registers = thread::interrupted();
    devkit::platform::fault(sp, false, format_args!("stack overflow at PC {pc:08x}, SP {sp:08x}\n{registers}"));
}

/// Interrupts when the stack pointer goes below what `__devkit_stack_limit`
/// last set.
fn start_stack_monitor() {
    PCR.assist_conf().modify(|w| {
        w.set_assist_clk_en(true);
        w.set_assist_rst_en(false);
    });
    ASSIST_DEBUG.clock_gate().write(|w| w.set_clk_en(true));
    ASSIST_DEBUG.core_0_sp_min().write(|w| w.set_core_0_sp_min(0));
    ASSIST_DEBUG.core_0_sp_max().write(|w| w.set_core_0_sp_max(u32::MAX));
    ASSIST_DEBUG.core_0_intr_ena().modify(|w| w.set_core_0_sp_spill_min_ena(true));
    // ENA only makes it watch; RLS also makes it interrupt.
    ASSIST_DEBUG.core_0_intr_rls().modify(|w| w.set_core_0_sp_spill_min_rls(true));
}

#[code(kernel)]
#[unsafe(no_mangle)]
fn __devkit_stack_limit(limit: usize) {
    ASSIST_DEBUG.core_0_sp_min().write(|w| w.set_core_0_sp_min(limit as u32));
    ASSIST_DEBUG.core_0_intr_ena().modify(|w| w.set_core_0_sp_spill_min_ena(true));
}

/// Watching the stack pointer: SP_SPILL_MIN_ENA of the interrupt enable
/// register, and the lowest stack pointer 0x38 after that.
const MONITOR: usize = ASSIST_DEBUG.core_0_intr_ena().address();
const MONITOR_ENA: usize = 1 << 8;
const MONITOR_MIN: usize = 0x38;

// For the arch's traps, while they move the stack pointer: they may only change
// t0 and t2, return to t1, and `_on` takes the limit in t2.
core::arch::global_asm!(
    ".section .code.kernel.__devkit_stack_monitor, \"ax\"",
    ".global __devkit_stack_monitor_off",
    "__devkit_stack_monitor_off:",
    "li t0, {monitor}",
    "lw t2, 0(t0)",
    "andi t2, t2, ~{ena}",
    "sw t2, 0(t0)",
    "jr t1",
    ".global __devkit_stack_monitor_on",
    "__devkit_stack_monitor_on:",
    "li t0, {monitor}",
    "sw t2, {min}(t0)",
    "lw t2, 0(t0)",
    "ori t2, t2, {ena}",
    "sw t2, 0(t0)",
    "jr t1",
    monitor = const MONITOR,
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

pub(crate) fn init_heap() {
    let (start, end) = (&raw mut _heap_start, &raw mut _heap_end);
    let region = HeapRegion {
        start,
        len: end.addr() - start.addr(),
        caps: Caps::DEFAULT | Caps::INTERNAL | Caps::DMA,
        cache_line: 1,
    };
    unsafe { heap::add_region(region) }.unwrap();
}

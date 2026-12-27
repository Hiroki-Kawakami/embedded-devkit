/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::cell::UnsafeCell;
use core::fmt::Display;
use core::ops::Range;
use core::ptr;

use arch::{interrupt, thread};
use devkit::heap::{self, Caps, HeapRegion};
use devkit::platform::Platform;
use devkit_config::soc::{PSRAM_ADDRESS, PSRAM_SIZE};

use crate::cores::{self, CORES, core};
use crate::{pmp, sync, system, time};

struct Sim;

devkit::platform!(Sim);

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

unsafe impl Platform for Sim {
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
        time::now()
    }

    fn turn_off_interrupts() {
        interrupt::turn_off();
    }

    fn reset() -> ! {
        system::reset()
    }

    // The flash can be read while it is written.
    fn hold_interrupts() -> usize {
        0
    }

    unsafe fn release_interrupts(_held: usize) {}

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
        cores::interrupt_self();
    }

    fn set_alarm(time: u64) {
        time::set_alarm(time);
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
        unsafe { init_core(stack.clone()) };
        stack
    }

    unsafe fn start_core(_core: usize, interrupt_stack: Range<usize>, entry: extern "C" fn() -> !) {
        unsafe { cores::start_core1(interrupt_stack, entry) };
    }

    unsafe fn leave_interrupt_stack(stack_end: usize, entry: extern "C" fn(*mut ()) -> !) -> ! {
        unsafe { thread::leave_interrupt_stack(stack_end, entry) }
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

/// What the kernel needs of the calling core: its traps, its interrupts and
/// the guard of its stack.
///
/// # Safety
/// As for `arch::thread::init`.
pub(crate) unsafe fn init_core(interrupt_stack: Range<usize>) {
    pmp::init_core();
    time::set_alarm(u64::MAX);
    unsafe { thread::init(interrupt_stack) };
    crate::interrupt::init_core();
}

// Those of stacks are where they start to grow down from.
unsafe extern "C" {
    static mut _heap_start: u8;
    static mut _heap_end: u8;
    static _stack_start: u8;
    static _interrupt_stack_start: u8;
}

fn add_heap(start: usize, len: usize, kind: Caps) {
    let region = HeapRegion {
        start: ptr::with_exposed_provenance_mut(start),
        len,
        caps: Caps::DEFAULT | kind | Caps::DMA,
        cache_line: 1,
    };
    unsafe { heap::add_region(region) }.unwrap();
}

pub(crate) fn init_heap() {
    let (start, end) = (&raw mut _heap_start, &raw mut _heap_end);
    add_heap(start.expose_provenance(), end.addr() - start.addr(), Caps::INTERNAL);
    if PSRAM_SIZE != 0 {
        add_heap(PSRAM_ADDRESS as usize, PSRAM_SIZE as usize, Caps::EXTERNAL);
    }
}

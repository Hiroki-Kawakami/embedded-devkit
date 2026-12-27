/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::cell::UnsafeCell;
use core::fmt::Display;
use core::ops::Range;
use core::ptr;

use devkit::heap::{self, Caps, HeapRegion};
use devkit::platform::Platform;

use arch::{interrupt, thread};
use crate::cores::{self, core};
use crate::{reboot, sync, time};

struct Rp2350;

devkit::platform!(Rp2350);

/// Not atomic, as each core only accesses its own, with interrupts off.
struct Current([UnsafeCell<*mut ()>; 2]);

unsafe impl Sync for Current {}

static CURRENT: Current = Current([const { UnsafeCell::new(ptr::null_mut()) }; 2]);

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

unsafe impl Platform for Rp2350 {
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
        interrupt::is_on() && !crate::interrupt::is_handling()
    }

    fn now() -> u64 {
        time::now()
    }

    fn turn_off_interrupts() {
        interrupt::turn_off();
    }

    fn reset() -> ! {
        reboot::into_application()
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
        #[cfg(devkit_arch = "rv32imac")]
        crate::interrupt::request_switch();
    }

    fn set_alarm(time: u64) {
        time::set_alarm(core(), time);
    }

    fn interrupt_core(_core: usize) {
        cores::interrupt_other();
    }

    fn idle() {
        thread::idle();
    }

    fn main_stack() -> Range<usize> {
        (&raw const _heap_end).addr()..(&raw const _stack_start).addr()
    }

    unsafe fn start() -> Range<usize> {
        let stack = (&raw const _stack_start).addr()..(&raw const _interrupt_stack_start).addr();
        #[cfg(devkit_arch = "armv8m")]
        unsafe {
            thread::init();
            thread::split_stack(stack.start, stack.end);
        }
        #[cfg(devkit_arch = "rv32imac")]
        unsafe {
            crate::interrupt::init_core();
            crate::pmp::init_core();
            thread::init(stack.clone());
        }
        time::init_alarm(0);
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
}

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

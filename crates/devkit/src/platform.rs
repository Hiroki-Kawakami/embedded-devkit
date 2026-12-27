/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What devkit-core needs from the arch and soc crates. `platform!` binds it by
 * the linker, so it works before anything is initialized.
 */

use core::fmt::Display;
use core::ops::Range;

#[cfg(target_os = "none")]
pub use crate::thread::kernel::{
    alarm, call_on, fault, interrupted, report_calls, start, switch, without_flash,
};

/// How much of the start of each stack is guarded. Stacks start at multiples of
/// it.
pub const STACK_GUARD: usize = 32;
/// Stacks end at multiples of this.
pub const STACK_ALIGN: usize = 8;

/// # Safety
/// The implementation must do what each function says.
pub unsafe trait Platform {
    /// Turns interrupts off on this core, and keeps the other cores out of
    /// critical sections. Nests. Returns what `critical_exit` takes.
    fn critical_enter() -> bool;

    /// As `critical_enter`, but `None`, with interrupts as they were, if
    /// another core is in a critical section.
    fn critical_try_enter() -> Option<bool>;

    /// # Safety
    /// Ends the last `critical_enter`, which returned `restore`.
    unsafe fn critical_exit(restore: bool);

    /// Whether interrupts are on, and this is not an interrupt handler.
    fn can_wait() -> bool;

    /// Microseconds since boot. Never goes back, on any core.
    fn now() -> u64;

    fn turn_off_interrupts();

    /// Resets the chip, which starts the program in flash.
    fn reset() -> !;

    /// Turns off the interrupts of the calling core that cannot be handled
    /// while the flash is unreadable: all but those of the top priority whose
    /// handlers are in RAM, or none if no code runs from the flash. Returns
    /// what `release_interrupts` takes.
    fn hold_interrupts() -> usize;

    /// # Safety
    /// Ends the last `hold_interrupts` of the calling core, which returned
    /// `held`.
    unsafe fn release_interrupts(held: usize);

    /// The number of the calling core. The first is 0.
    fn core() -> usize;

    /// What `set_current` last set on the calling core, null at first. Must
    /// work while the caller may move to another core.
    fn current() -> *mut ();

    /// # Safety
    /// Only for the kernel.
    unsafe fn set_current(current: *mut ());

    /// Calls `switch` on the calling core, once interrupts are on and no
    /// handler runs. `switch` takes the stack pointer of what was interrupted,
    /// with its registers saved on its stack, and returns that of what to
    /// continue, whose registers are then restored. It must not run on the
    /// stack of either.
    fn request_switch();

    /// Calls `alarm` on the calling core at `time` or later, instead of when
    /// it was last set for. It may also be called earlier. It, `switch` and
    /// `interrupted` must not interrupt other handlers.
    fn set_alarm(time: u64);

    /// Calls `interrupted` on another core, which has started. Once may be
    /// enough for several calls of this.
    fn interrupt_core(core: usize);

    /// Returns after an interrupt. May return at any time.
    fn idle();

    /// The stack that `main` runs on.
    fn main_stack() -> Range<usize>;

    /// Stops using `main_stack` for interrupts, and allows for `switch` and
    /// `alarm`. Returns the stack for interrupts, whose start is guarded from
    /// now on. Called once, on the first core with interrupts off.
    ///
    /// # Safety
    /// Only for the kernel.
    unsafe fn start() -> Range<usize>;

    /// Starts another core, which allows for the same and calls `entry` with
    /// interrupts off. It runs on the stack for its interrupts, whose start is
    /// guarded. Called on the first core, after `start`.
    ///
    /// # Safety
    /// Only for the kernel.
    unsafe fn start_core(core: usize, interrupt_stack: Range<usize>, entry: extern "C" fn() -> !);

    /// On a core that `start_core` started, leaves the stack for interrupts to
    /// them, turns them on and calls `entry` with null.
    ///
    /// # Safety
    /// Only for the kernel. `stack_end` is the end of a stack not in use.
    unsafe fn leave_interrupt_stack(stack_end: usize, entry: extern "C" fn(*mut ()) -> !) -> !;

    /// The most a thread's stack takes for its registers while it is switched
    /// away from, besides what it used.
    fn switch_frame() -> usize;

    /// Returns the stack pointer for `switch` to continue at `entry`, with
    /// interrupts on. `stack_end` is the end of its stack.
    ///
    /// # Safety
    /// The stack must be valid and not in use.
    unsafe fn init_context(stack_end: usize, entry: extern "C" fn(*mut ()) -> !, arg: *mut ()) -> usize;

    /// Makes the calling core detect the stack growing into the `STACK_GUARD`
    /// bytes at `start`, instead of into those of the last call.
    ///
    /// # Safety
    /// Nothing may access them.
    unsafe fn guard_stack(start: usize);

    /// Calls `report` with the stack pointer, and with lines of names and values
    /// of the registers that the calls so far can be found with: `PC`, `SP` and
    /// those that functions leave as they were for their callers.
    fn with_registers(report: &mut dyn FnMut(usize, &dyn Display));

    /// Writes the data caches' lines of the range out to memory. Nothing to do
    /// without data caches that hardware bypasses.
    fn cache_writeback(start: usize, len: usize) {
        let _ = (start, len);
    }

    /// Drops the data caches' lines of the range.
    ///
    /// # Safety
    /// What was written to them and not written back is lost.
    unsafe fn cache_invalidate(start: usize, len: usize) {
        let _ = (start, len);
    }
}

/// Makes a type that implements `Platform` the one devkit-core uses.
#[macro_export]
macro_rules! platform {
    ($platform:ty) => {
        const _: () = {
            use $crate::platform::Platform;

            #[$crate::code(kernel)]
            #[unsafe(no_mangle)]
            fn __devkit_critical_enter() -> bool {
                <$platform as Platform>::critical_enter()
            }

            #[$crate::code(kernel)]
            #[unsafe(no_mangle)]
            fn __devkit_critical_try_enter() -> Option<bool> {
                <$platform as Platform>::critical_try_enter()
            }

            #[$crate::code(kernel)]
            #[unsafe(no_mangle)]
            unsafe fn __devkit_critical_exit(restore: bool) {
                unsafe { <$platform as Platform>::critical_exit(restore) }
            }

            #[$crate::code(kernel)]
            #[unsafe(no_mangle)]
            fn __devkit_can_wait() -> bool {
                <$platform as Platform>::can_wait()
            }

            #[$crate::code(kernel)]
            #[unsafe(no_mangle)]
            fn __devkit_now() -> u64 {
                <$platform as Platform>::now()
            }

            #[unsafe(no_mangle)]
            fn __devkit_turn_off_interrupts() {
                <$platform as Platform>::turn_off_interrupts()
            }

            #[unsafe(no_mangle)]
            fn __devkit_reset() -> ! {
                <$platform as Platform>::reset()
            }

            #[unsafe(no_mangle)]
            fn __devkit_hold_interrupts() -> usize {
                <$platform as Platform>::hold_interrupts()
            }

            #[unsafe(no_mangle)]
            unsafe fn __devkit_release_interrupts(held: usize) {
                unsafe { <$platform as Platform>::release_interrupts(held) }
            }

            #[$crate::code(kernel)]
            #[unsafe(no_mangle)]
            fn __devkit_core() -> usize {
                <$platform as Platform>::core()
            }

            #[$crate::code(kernel)]
            #[unsafe(no_mangle)]
            fn __devkit_current() -> *mut () {
                <$platform as Platform>::current()
            }

            #[$crate::code(kernel)]
            #[unsafe(no_mangle)]
            unsafe fn __devkit_set_current(current: *mut ()) {
                unsafe { <$platform as Platform>::set_current(current) }
            }

            #[$crate::code(kernel)]
            #[unsafe(no_mangle)]
            fn __devkit_request_switch() {
                <$platform as Platform>::request_switch()
            }

            #[$crate::code(kernel)]
            #[unsafe(no_mangle)]
            fn __devkit_set_alarm(time: u64) {
                <$platform as Platform>::set_alarm(time)
            }

            #[$crate::code(kernel)]
            #[unsafe(no_mangle)]
            fn __devkit_interrupt_core(core: usize) {
                <$platform as Platform>::interrupt_core(core)
            }

            #[unsafe(no_mangle)]
            fn __devkit_idle() {
                <$platform as Platform>::idle()
            }

            #[unsafe(no_mangle)]
            fn __devkit_main_stack() -> ::core::ops::Range<usize> {
                <$platform as Platform>::main_stack()
            }

            #[unsafe(no_mangle)]
            unsafe fn __devkit_start_kernel() -> ::core::ops::Range<usize> {
                unsafe { <$platform as Platform>::start() }
            }

            #[unsafe(no_mangle)]
            unsafe fn __devkit_start_core(
                core: usize,
                interrupt_stack: ::core::ops::Range<usize>,
                entry: extern "C" fn() -> !,
            ) {
                unsafe { <$platform as Platform>::start_core(core, interrupt_stack, entry) }
            }

            #[unsafe(no_mangle)]
            unsafe fn __devkit_leave_interrupt_stack(
                stack_end: usize,
                entry: extern "C" fn(*mut ()) -> !,
            ) -> ! {
                unsafe { <$platform as Platform>::leave_interrupt_stack(stack_end, entry) }
            }

            #[unsafe(no_mangle)]
            fn __devkit_switch_frame() -> usize {
                <$platform as Platform>::switch_frame()
            }

            #[unsafe(no_mangle)]
            unsafe fn __devkit_init_context(
                stack_end: usize,
                entry: extern "C" fn(*mut ()) -> !,
                arg: *mut (),
            ) -> usize {
                unsafe { <$platform as Platform>::init_context(stack_end, entry, arg) }
            }

            #[$crate::code(kernel)]
            #[unsafe(no_mangle)]
            unsafe fn __devkit_guard_stack(start: usize) {
                unsafe { <$platform as Platform>::guard_stack(start) }
            }

            #[unsafe(no_mangle)]
            fn __devkit_with_registers(report: &mut dyn FnMut(usize, &dyn ::core::fmt::Display)) {
                <$platform as Platform>::with_registers(report)
            }

            #[unsafe(no_mangle)]
            fn __devkit_cache_writeback(start: usize, len: usize) {
                <$platform as Platform>::cache_writeback(start, len)
            }

            #[unsafe(no_mangle)]
            unsafe fn __devkit_cache_invalidate(start: usize, len: usize) {
                unsafe { <$platform as Platform>::cache_invalidate(start, len) }
            }
        };
    };
}

unsafe extern "Rust" {
    pub(crate) safe fn __devkit_critical_enter() -> bool;
    pub(crate) safe fn __devkit_critical_try_enter() -> Option<bool>;
    pub(crate) fn __devkit_critical_exit(restore: bool);
    pub(crate) safe fn __devkit_can_wait() -> bool;
    pub(crate) safe fn __devkit_now() -> u64;
    #[cfg(devkit_console_format = "packet")]
    pub(crate) safe fn __devkit_reset() -> !;
    pub(crate) safe fn __devkit_cache_writeback(start: usize, len: usize);
    pub(crate) fn __devkit_cache_invalidate(start: usize, len: usize);
}

#[cfg(devkit_console_format = "packet")]
pub(crate) use __devkit_reset as reset;

pub(crate) use {
    __devkit_cache_invalidate as cache_invalidate, __devkit_cache_writeback as cache_writeback,
    __devkit_can_wait as can_wait, __devkit_critical_enter as critical_enter, __devkit_critical_exit as critical_exit,
    __devkit_critical_try_enter as critical_try_enter, __devkit_now as now,
};

#[cfg(target_os = "none")]
mod kernel {
    use super::{Display, Range};

    unsafe extern "Rust" {
        pub(crate) safe fn __devkit_turn_off_interrupts();
        pub(crate) safe fn __devkit_hold_interrupts() -> usize;
        pub(crate) fn __devkit_release_interrupts(held: usize);
        pub(crate) safe fn __devkit_core() -> usize;
        pub(crate) safe fn __devkit_current() -> *mut ();
        pub(crate) fn __devkit_set_current(current: *mut ());
        pub(crate) safe fn __devkit_request_switch();
        pub(crate) safe fn __devkit_set_alarm(time: u64);
        pub(crate) safe fn __devkit_interrupt_core(core: usize);
        pub(crate) safe fn __devkit_idle();
        pub(crate) safe fn __devkit_main_stack() -> Range<usize>;
        pub(crate) fn __devkit_start_kernel() -> Range<usize>;
        pub(crate) fn __devkit_start_core(core: usize, interrupt_stack: Range<usize>, entry: extern "C" fn() -> !);
        pub(crate) fn __devkit_leave_interrupt_stack(stack_end: usize, entry: extern "C" fn(*mut ()) -> !) -> !;
        pub(crate) safe fn __devkit_switch_frame() -> usize;
        pub(crate) fn __devkit_init_context(
            stack_end: usize,
            entry: extern "C" fn(*mut ()) -> !,
            arg: *mut (),
        ) -> usize;
        pub(crate) fn __devkit_guard_stack(start: usize);
        pub(crate) safe fn __devkit_with_registers(report: &mut dyn FnMut(usize, &dyn Display));
    }
}

#[cfg(target_os = "none")]
pub(crate) use kernel::{
    __devkit_core as core, __devkit_current as current, __devkit_guard_stack as guard_stack,
    __devkit_hold_interrupts as hold_interrupts, __devkit_idle as idle, __devkit_init_context as init_context,
    __devkit_interrupt_core as interrupt_core, __devkit_leave_interrupt_stack as leave_interrupt_stack,
    __devkit_main_stack as main_stack, __devkit_release_interrupts as release_interrupts,
    __devkit_request_switch as request_switch, __devkit_set_alarm as set_alarm, __devkit_set_current as set_current,
    __devkit_start_core as start_core, __devkit_start_kernel as start_kernel,
    __devkit_switch_frame as switch_frame, __devkit_turn_off_interrupts as turn_off_interrupts,
    __devkit_with_registers as with_registers,
};

/// The platform on an OS, for unit tests: threads for cores, without interrupts.
#[cfg(not(target_os = "none"))]
pub(crate) mod host {
    use std::cell::Cell;
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;
    use std::time::Instant;

    static LOCKED: AtomicBool = AtomicBool::new(false);

    thread_local! {
        pub static DEPTH: Cell<u32> = const { Cell::new(0) };
        /// Stands in for running an interrupt handler.
        pub static IN_INTERRUPT: Cell<bool> = const { Cell::new(false) };
    }

    #[unsafe(no_mangle)]
    fn __devkit_critical_enter() -> bool {
        if DEPTH.get() == 0 {
            while LOCKED.swap(true, Ordering::Acquire) {
                thread::yield_now();
            }
        }
        DEPTH.set(DEPTH.get() + 1);
        false
    }

    #[unsafe(no_mangle)]
    fn __devkit_critical_try_enter() -> Option<bool> {
        if DEPTH.get() == 0 && LOCKED.swap(true, Ordering::Acquire) {
            return None;
        }
        DEPTH.set(DEPTH.get() + 1);
        Some(false)
    }

    #[unsafe(no_mangle)]
    unsafe fn __devkit_critical_exit(_restore: bool) {
        DEPTH.set(DEPTH.get() - 1);
        if DEPTH.get() == 0 {
            LOCKED.store(false, Ordering::Release);
        }
    }

    #[unsafe(no_mangle)]
    fn __devkit_can_wait() -> bool {
        DEPTH.get() == 0 && !IN_INTERRUPT.get()
    }

    #[unsafe(no_mangle)]
    fn __devkit_now() -> u64 {
        static START: OnceLock<Instant> = OnceLock::new();
        START.get_or_init(Instant::now).elapsed().as_micros() as u64
    }

    #[unsafe(no_mangle)]
    fn __devkit_reset() -> ! {
        std::process::exit(0)
    }

    #[unsafe(no_mangle)]
    fn __devkit_cache_writeback(_start: usize, _len: usize) {}

    #[unsafe(no_mangle)]
    unsafe fn __devkit_cache_invalidate(_start: usize, _len: usize) {}
}

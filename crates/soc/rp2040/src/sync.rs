/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The locks that devkit-core and the arch crate need, with the spinlocks of
 * SIO (RP2040 datasheet, 2.3.1.3).
 */

use core::arch::asm;
use core::cell::UnsafeCell;

use arch_armv6m::interrupt;
use devkit_core::code;
use devkit_core::time::{Duration, Instant};

use crate::regs::SIO;

const ATOMIC_LOCK: usize = 30;
const CRITICAL_LOCK: usize = 31;

/// How many critical sections each core is in. Not atomic, which would take
/// the other lock: a core only accesses its own, with interrupts off.
struct Depth([UnsafeCell<u32>; 2]);

unsafe impl Sync for Depth {}

static DEPTH: Depth = Depth([const { UnsafeCell::new(0) }; 2]);

/// Releases the locks, which a reset of only the cores leaves taken.
pub(crate) fn init() {
    unlock(ATOMIC_LOCK);
    unlock(CRITICAL_LOCK);
}

// Reading a spinlock takes it, unless it reads 0.
fn try_lock(lock: usize) -> bool {
    SIO.spinlock(lock).read() != 0
}

fn unlock(lock: usize) {
    SIO.spinlock(lock).write_value(0);
}

// Also keeps the compiler from moving memory accesses across it.
fn barrier() {
    unsafe { asm!("dmb", options(nostack, preserves_flags)) };
}

#[code(kernel)]
#[unsafe(no_mangle)]
fn __devkit_atomic_lock() {
    while !try_lock(ATOMIC_LOCK) {}
}

#[code(kernel)]
#[unsafe(no_mangle)]
fn __devkit_atomic_unlock() {
    unlock(ATOMIC_LOCK);
}

#[inline(always)]
pub(crate) fn critical_enter() -> bool {
    let on = interrupt::is_on();
    loop {
        interrupt::turn_off();
        let depth = unsafe { &mut *DEPTH.0[SIO.cpuid().read() as usize].get() };
        if *depth > 0 || try_lock(CRITICAL_LOCK) {
            *depth += 1;
            barrier();
            return on;
        }
        // Lets interrupts in while the other core has the lock.
        if on {
            unsafe { interrupt::turn_on() };
        }
    }
}

/// Runs `f` in a critical section, unless another core keeps the lock for
/// `timeout`, as one stuck in its own after a panic would.
pub(crate) fn critical_within<R>(timeout: Duration, f: impl FnOnce() -> R) -> Option<R> {
    let on = interrupt::is_on();
    interrupt::turn_off();
    let depth = unsafe { &mut *DEPTH.0[SIO.cpuid().read() as usize].get() };
    let start = Instant::now();
    while *depth == 0 && !try_lock(CRITICAL_LOCK) {
        if start.elapsed() >= timeout {
            if on {
                unsafe { interrupt::turn_on() };
            }
            return None;
        }
    }
    *depth += 1;
    barrier();
    let out = f();
    unsafe { critical_exit(on) };
    Some(out)
}

/// # Safety
/// As for `Platform::critical_exit`.
#[inline(always)]
pub(crate) unsafe fn critical_exit(on: bool) {
    let depth = unsafe { &mut *DEPTH.0[SIO.cpuid().read() as usize].get() };
    *depth -= 1;
    if *depth == 0 {
        barrier();
        unlock(CRITICAL_LOCK);
    }
    if on {
        unsafe { interrupt::turn_on() };
    }
}

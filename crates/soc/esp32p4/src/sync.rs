/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Critical sections across both cores: interrupts off, and a lock.
 */

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, Ordering};

use arch_rv32imafc::interrupt;

use crate::cores::{CORES, core};

static LOCK: AtomicBool = AtomicBool::new(false);

/// How many critical sections each core is in. A core only accesses its own,
/// with interrupts off.
struct Depth([UnsafeCell<u32>; CORES]);

unsafe impl Sync for Depth {}

static DEPTH: Depth = Depth([const { UnsafeCell::new(0) }; CORES]);

#[inline(always)]
pub(crate) fn critical_enter() -> bool {
    let on = interrupt::is_on();
    loop {
        interrupt::turn_off();
        let depth = unsafe { &mut *DEPTH.0[core()].get() };
        if *depth > 0 || LOCK.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_ok() {
            *depth += 1;
            return on;
        }
        // Lets interrupts in while the other core has the lock.
        if on {
            unsafe { interrupt::turn_on() };
        }
    }
}

#[inline(always)]
pub(crate) fn critical_try_enter() -> Option<bool> {
    let on = interrupt::is_on();
    interrupt::turn_off();
    let depth = unsafe { &mut *DEPTH.0[core()].get() };
    if *depth > 0 || LOCK.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_ok() {
        *depth += 1;
        return Some(on);
    }
    if on {
        unsafe { interrupt::turn_on() };
    }
    None
}

/// # Safety
/// As for `Platform::critical_exit`.
#[inline(always)]
pub(crate) unsafe fn critical_exit(on: bool) {
    let depth = unsafe { &mut *DEPTH.0[core()].get() };
    *depth -= 1;
    if *depth == 0 {
        LOCK.store(false, Ordering::Release);
    }
    if on {
        unsafe { interrupt::turn_on() };
    }
}

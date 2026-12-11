/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The critical section that devkit-core needs, across both cores.
 */

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, Ordering};

#[cfg(devkit_arch = "armv8m")]
use devkit_core::reg::{RW, Reg};

use crate::arch::interrupt;
use crate::cores::core;

#[cfg(devkit_arch = "armv8m")]
const ACTLR: Reg<u32, RW> = unsafe { Reg::new(0xe000_e008) };
#[cfg(devkit_arch = "armv8m")]
const ACTLR_EXTEXCLALL: u32 = 1 << 29;

/// Not a spinlock of SIO, which writes to other registers of SIO can release
/// (RP2350-E2). An atomic in SRAM, which the global exclusive monitor covers.
static LOCK: AtomicBool = AtomicBool::new(false);

/// On each core, before it shares atomics with the other. Without it, a
/// Cortex-M33 checks exclusive accesses to SRAM, which has no MPU region
/// marking it shareable, only against its own monitor, so both cores can win
/// the same compare-exchange. Hazard3s always use the global monitor.
pub(crate) fn init_core() {
    #[cfg(devkit_arch = "armv8m")]
    ACTLR.modify(|w| *w |= ACTLR_EXTEXCLALL);
}

/// How many critical sections each core is in. Not atomic: a core only
/// accesses its own, with interrupts off.
struct Depth([UnsafeCell<u32>; 2]);

unsafe impl Sync for Depth {}

static DEPTH: Depth = Depth([const { UnsafeCell::new(0) }; 2]);

fn try_lock() -> bool {
    LOCK.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_ok()
}

#[inline(always)]
pub(crate) fn critical_enter() -> bool {
    let on = interrupt::is_on();
    loop {
        interrupt::turn_off();
        let depth = unsafe { &mut *DEPTH.0[core()].get() };
        if *depth > 0 || try_lock() {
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
    if *depth > 0 || try_lock() {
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

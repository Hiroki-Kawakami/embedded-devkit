/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The microsecond timer (RP2040 datasheet, 4.6), which the watchdog ticks.
 * Alarm n is for the kernel on core n.
 */

use core::ptr::null_mut;

use devkit_core::code;

use crate::config::XOSC_HZ;
use crate::cores::core;
use crate::interrupt::{Interrupt, Irq};
use crate::regs::{TIMER, WATCHDOG};
use crate::{AtomicBits, resets};

const _: () = assert!(XOSC_HZ.is_multiple_of(1_000_000), "xosc-hz must be a whole number of MHz");

const IRQS: [Irq; 2] = [Irq::Timer0, Irq::Timer1];
/// An alarm only compares the lower 32 bits of the time.
const MAX_DISTANCE: u64 = 1 << 31;

/// After the clocks, as the tick is made from clk_ref. Time starts at 0.
pub(crate) fn init() {
    WATCHDOG.tick().write(|w| {
        w.set_cycles(XOSC_HZ / 1_000_000);
        w.set_enable(true);
    });
    resets::cycle(|w| w.set_timer(true));
}

#[inline(always)]
pub(crate) fn now() -> u64 {
    // Not TIMEHR and TIMELR, which latch for both cores at once.
    let mut high = TIMER.timerawh().read();
    loop {
        let low = TIMER.timerawl().read();
        let again = TIMER.timerawh().read();
        if high == again {
            return (high as u64) << 32 | low as u64;
        }
        high = again;
    }
}

/// For the calling core, which is `core`. With interrupts off.
pub(crate) fn init_alarm(core: usize) {
    TIMER.inte().set_bits(|w| w.0 = 1 << core);
    let interrupt = unsafe { Interrupt::new(IRQS[core], None, alarm, null_mut()) }.unwrap();
    interrupt.set_priority(3);
    interrupt.enable();
    core::mem::forget(interrupt);
}

#[code(kernel)]
unsafe fn alarm(_: *mut ()) {
    TIMER.intr().write(|w| w.0 = 1 << core());
    devkit_core::platform::alarm();
}

/// For the calling core, which is `core`. With interrupts off.
#[code(kernel)]
pub(crate) fn set_alarm(core: usize, time: u64) {
    TIMER.armed().write(|w| w.0 = 1 << core);
    if time == u64::MAX {
        return;
    }
    let start = now();
    let distance = time.saturating_sub(start).min(MAX_DISTANCE);
    TIMER.alarm(core).write_value((start + distance) as u32);
    // It may have been missed while it was being set.
    if now() >= start + distance {
        arch_armv6m::interrupt::set_pending(IRQS[core] as usize);
    }
}

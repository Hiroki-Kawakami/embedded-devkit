/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * TIMER0 (RP2350 datasheet, chapter 12), which a tick generator of TICKS ticks.
 * Alarm n is for the kernel on core n.
 */

use core::ptr::null_mut;

use devkit_core::code;

use crate::config::XOSC_HZ;
use crate::cores::core;
use crate::interrupt::{Interrupt, Irq};
use crate::regs::{TICKS, TIMER0};
use crate::{AtomicBits, resets};

const _: () = assert!(XOSC_HZ.is_multiple_of(1_000_000), "xosc-hz must be a whole number of MHz");

const TICK_TIMER0: usize = 0;
const IRQS: [Irq; 2] = [Irq::Timer00, Irq::Timer01];
/// An alarm only compares the lower 32 bits of the time.
const MAX_DISTANCE: u64 = 1 << 31;

/// After the clocks, as the tick is made from clk_ref. Time starts at 0.
pub(crate) fn init() {
    // Its cycles must not change while it runs.
    TICKS.timer_ctrl(TICK_TIMER0).write(|w| w.set_enable(false));
    while TICKS.timer_ctrl(TICK_TIMER0).read().running() {}
    TICKS.timer_cycles(TICK_TIMER0).write(|w| w.set_timer_cycles(XOSC_HZ / 1_000_000));
    TICKS.timer_ctrl(TICK_TIMER0).write(|w| w.set_enable(true));
    resets::cycle(|w| w.set_timer0(true));
}

#[inline(always)]
pub(crate) fn now() -> u64 {
    // Not TIMEHR and TIMELR, which latch for both cores at once.
    let mut high = TIMER0.timerawh().read();
    loop {
        let low = TIMER0.timerawl().read();
        let again = TIMER0.timerawh().read();
        if high == again {
            return (high as u64) << 32 | low as u64;
        }
        high = again;
    }
}

/// For the calling core, which is `core`. With interrupts off.
pub(crate) fn init_alarm(core: usize) {
    TIMER0.inte().set_bits(|w| w.0 = 1 << core);
    let interrupt = unsafe { Interrupt::new(IRQS[core], None, alarm, null_mut()) }.unwrap();
    interrupt.set_priority(3);
    interrupt.enable();
    core::mem::forget(interrupt);
}

#[code(kernel)]
unsafe fn alarm(_: *mut ()) {
    TIMER0.intr().write(|w| w.0 = 1 << core());
    devkit_core::platform::alarm();
}

/// For the calling core, which is `core`. With interrupts off.
#[code(kernel)]
pub(crate) fn set_alarm(core: usize, time: u64) {
    TIMER0.armed().write(|w| w.0 = 1 << core);
    if time == u64::MAX {
        return;
    }
    let start = now();
    let distance = time.saturating_sub(start).min(MAX_DISTANCE);
    TIMER0.alarm(core).write_value((start + distance) as u32);
    // It may have been missed while it was being set.
    if now() >= start + distance {
        arch_armv8m::interrupt::set_pending(IRQS[core] as usize);
    }
}

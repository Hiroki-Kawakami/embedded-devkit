/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The microsecond timer (RP2040 datasheet, 4.6), which the watchdog ticks.
 * Alarm n is for the kernel on core n.
 */

use core::ptr::null_mut;

use devkit_core::code;
use driver_raspberrypi::timer::Timer;

use crate::config::XOSC_HZ;
use crate::cores::core;
use crate::interrupt::{Interrupt, Irq, LOWEST_PRIORITY};
use crate::regs::WATCHDOG;
use crate::resets;

const _: () = assert!(XOSC_HZ.is_multiple_of(1_000_000), "xosc-hz must be a whole number of MHz");

const TIMER: Timer = unsafe { Timer::new(0x4005_4000) };
const IRQS: [Irq; 2] = [Irq::Timer0, Irq::Timer1];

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
    TIMER.now()
}

/// For the calling core, which is `core`. With interrupts off.
pub(crate) fn init_alarm(core: usize) {
    TIMER.enable_alarm(core);
    let interrupt = unsafe { Interrupt::new(IRQS[core], None, alarm, null_mut()) }.unwrap();
    interrupt.set_priority(LOWEST_PRIORITY);
    interrupt.enable();
    core::mem::forget(interrupt);
}

#[code(kernel)]
unsafe fn alarm(_: *mut ()) {
    TIMER.clear_alarm(core());
    devkit_core::platform::alarm();
}

/// For the calling core, which is `core`. With interrupts off.
#[code(kernel)]
pub(crate) fn set_alarm(core: usize, time: u64) {
    let time = if time == u64::MAX { None } else { Some(time) };
    if !TIMER.set_alarm(core, time) {
        arch_armv6m::interrupt::set_pending(IRQS[core] as usize);
    }
}

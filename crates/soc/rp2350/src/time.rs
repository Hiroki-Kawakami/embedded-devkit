/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * TIMER0 (RP2350 datasheet, chapter 12), which a tick generator of TICKS ticks.
 * Alarm n is for the kernel on core n.
 */

use core::ptr::null_mut;

use devkit::code;
use devkit_config::soc_rp2350::XOSC_HZ;
use driver_raspberrypi::timer::Timer;

use crate::cores::core;
use crate::interrupt::{Interrupt, Irq, LOWEST_PRIORITY, set_pending_here};
use crate::regs::TICKS;
use crate::resets;

const _: () = assert!(XOSC_HZ.is_multiple_of(1_000_000), "xosc-hz must be a whole number of MHz");

const TIMER0: Timer = unsafe { Timer::new(0x400b_0000) };
const TICK_TIMER0: usize = 0;
const IRQS: [Irq; 2] = [Irq::Timer00, Irq::Timer01];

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
    TIMER0.now()
}

/// For the calling core, which is `core`. With interrupts off.
pub(crate) fn init_alarm(core: usize) {
    TIMER0.enable_alarm(core);
    let interrupt = unsafe { Interrupt::new(IRQS[core], None, alarm, null_mut()) }.unwrap();
    interrupt.set_priority(LOWEST_PRIORITY);
    interrupt.enable();
    core::mem::forget(interrupt);
}

#[code(kernel)]
unsafe fn alarm(_: *mut ()) {
    TIMER0.clear_alarm(core());
    devkit::platform::alarm();
}

/// For the calling core, which is `core`. With interrupts off.
#[code(kernel)]
pub(crate) fn set_alarm(core: usize, time: u64) {
    let time = if time == u64::MAX { None } else { Some(time) };
    if !TIMER0.set_alarm(core, time) {
        set_pending_here(IRQS[core]);
    }
}

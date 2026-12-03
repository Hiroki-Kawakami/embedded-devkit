/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Time from unit 0 of the SYSTIMER, which counts at 16 MHz from the crystal.
 */

use devkit_core::code;

use crate::regs::{PCR, SYSTIMER};

const TICKS_PER_US_SHIFT: u32 = 4;
const MIN_DELAY_TICKS: u64 = 16;
/// The counter has 52 bits, which last for over 8000 years.
const COUNTER_MAX: u64 = (1 << 52) - 1;

pub(crate) fn init() {
    PCR.systimer_conf().modify(|w| {
        w.set_systimer_clk_en(true);
        w.set_systimer_rst_en(false);
    });
    PCR.systimer_func_clk_conf().modify(|w| {
        w.set_systimer_func_clk_sel(false);
        w.set_systimer_func_clk_en(true);
    });
    SYSTIMER.conf().modify(|w| w.set_timer_unit0_work_en(true));
}

/// Microseconds since the SYSTIMER started counting.
#[code(kernel)]
pub(crate) fn now() -> u64 {
    ticks() >> TICKS_PER_US_SHIFT
}

/// Makes comparator 0 compare with unit 0, once, and interrupt.
pub(crate) fn init_alarm() {
    SYSTIMER.target_conf(0).write(|w| {
        w.set_target_period_mode(false);
        w.set_target_timer_unit_sel(false);
    });
    SYSTIMER.conf().modify(|w| w.set_target0_work_en(true));
    SYSTIMER.int_ena().modify(|w| w.set_target0_int_ena(true));
}

/// Interrupts at `time` in microseconds, or as soon as it can.
#[code(kernel)]
pub(crate) fn set_alarm(time: u64) {
    let mut target = time.min(COUNTER_MAX >> TICKS_PER_US_SHIFT) << TICKS_PER_US_SHIFT;
    // The comparator only fires when the count reaches the target, so one that
    // is passed before it is loaded would never fire.
    loop {
        SYSTIMER.target_hi(0).write(|w| w.set_timer_target_hi((target >> 32) as u32));
        SYSTIMER.target_lo(0).write(|w| w.set_timer_target_lo(target as u32));
        SYSTIMER.comp_load(0).write(|w| w.set_timer_comp_load(true));
        let now = ticks();
        if target > now || SYSTIMER.int_raw().read().target0_int_raw() {
            return;
        }
        target = now + MIN_DELAY_TICKS;
    }
}

/// Clears the interrupt of the alarm.
#[code(kernel)]
pub(crate) fn clear_alarm() {
    SYSTIMER.int_clr().write(|w| w.set_target0_int_clr(true));
}

#[code(kernel)]
fn ticks() -> u64 {
    // Another context may take a snapshot between reading the halves: the low
    // half is read again until it is the same.
    loop {
        SYSTIMER.unit_op(0).write(|w| w.set_timer_unit_update(true));
        while !SYSTIMER.unit_op(0).read().timer_unit_value_valid() {}
        let low = SYSTIMER.unit_value_lo(0).read().timer_unit_value_lo();
        let high = SYSTIMER.unit_value_hi(0).read().timer_unit_value_hi();
        if SYSTIMER.unit_value_lo(0).read().timer_unit_value_lo() == low {
            return (high as u64) << 32 | low as u64;
        }
    }
}

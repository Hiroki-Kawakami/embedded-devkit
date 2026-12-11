/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Time from the SYSTIMER, which counts at 16 MHz from the crystal.
 */

use driver_espressif::systimer::Systimer;

use crate::regs::PCR;

pub(crate) const SYSTIMER: Systimer = unsafe { Systimer::new(0x6000_a000) };

pub(crate) fn init() {
    PCR.systimer_conf().modify(|w| {
        w.set_systimer_clk_en(true);
        w.set_systimer_rst_en(false);
    });
    PCR.systimer_func_clk_conf().modify(|w| {
        w.set_systimer_func_clk_sel(false);
        w.set_systimer_func_clk_en(true);
    });
    SYSTIMER.start();
}

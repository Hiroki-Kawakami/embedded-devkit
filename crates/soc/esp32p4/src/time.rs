/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Time from the SYSTIMER, which counts at 16 MHz from the crystal. Comparator
 * n is the alarm of core n.
 */

use driver_espressif::systimer::Systimer;

use crate::regs::HP_SYS_CLKRST;

pub(crate) const SYSTIMER: Systimer = unsafe { Systimer::new(0x500e_2000) };

pub(crate) fn init() {
    HP_SYS_CLKRST.soc_clk_ctrl2().modify(|w| w.set_reg_systimer_apb_clk_en(true));
    HP_SYS_CLKRST.peri_clk_ctrl21().modify(|w| {
        w.set_reg_systimer_clk_src_sel(false);
        w.set_reg_systimer_clk_en(true);
    });
    HP_SYS_CLKRST.hp_rst_en1().modify(|w| w.set_reg_rst_en_stimer(false));
    SYSTIMER.start();
}

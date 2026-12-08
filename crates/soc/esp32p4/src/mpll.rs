/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * MPLL, the PLL that the PSRAM is clocked from.
 */

use crate::regi2c::{self, MPLL};
use crate::regs::{HP_SYS_CLKRST, LP_AON_CLKRST, PMU};

const DHREF: u8 = 3;
const IR_CAL_RSTB: u8 = 1;
const DIV: u8 = 2;
const XTAL_MHZ: u32 = 40;
/// The crystal is divided by this before the PLL multiplies it.
const REF_DIV: u32 = 2;

/// Starts it at `mhz`, a multiple of 20 MHz, and waits until it runs at that.
pub(crate) fn start(mhz: u32) {
    let step = XTAL_MHZ / REF_DIV;
    assert!(mhz.is_multiple_of(step));
    PMU.rf_pwc().modify(|w| w.set_mspi_phy_xpd(true));
    LP_AON_CLKRST.hp_clk_ctrl().modify(|w| w.set_hp_mpll_500m_clk_en(true));
    HP_SYS_CLKRST.ana_pll_ctrl0().modify(|w| w.set_reg_mspi_cal_stop(false));
    regi2c::with(|| {
        let dhref = regi2c::read(&MPLL, DHREF);
        regi2c::write(&MPLL, DHREF, dhref | 3 << 4);
        let rstb = regi2c::read(&MPLL, IR_CAL_RSTB);
        regi2c::write(&MPLL, IR_CAL_RSTB, rstb & !(1 << 5));
        regi2c::write(&MPLL, IR_CAL_RSTB, rstb | 1 << 5);
        let div = (mhz / step - 1) as u8;
        regi2c::write(&MPLL, DIV, div << 3 | (REF_DIV - 1) as u8);
    });
    while !HP_SYS_CLKRST.ana_pll_ctrl0().read().reg_mspi_cal_end() {}
    HP_SYS_CLKRST.ana_pll_ctrl0().modify(|w| w.set_reg_mspi_cal_stop(true));
}

/// Whether `start` has run since a reset.
pub(crate) fn is_started() -> bool {
    HP_SYS_CLKRST.ana_pll_ctrl0().read().reg_mspi_cal_end()
}

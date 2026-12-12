/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The cores at 360 MHz from CPLL, MEM and SYS at 180 MHz, APB at 90 MHz.
 */

use devkit::time::{Duration, Instant};
use devkit_config::soc_esp32p4::CPU_CLOCK_HZ;

use crate::regi2c::{self, CPLL};
use crate::regs::{HP_SYS_CLKRST, LP_AON_CLKRST, PMU};
use crate::rom;

const XTAL_MHZ: u32 = 40;
const CPLL_MHZ: u32 = 360;
const _: () = assert!(CPU_CLOCK_HZ == CPLL_MHZ * 1_000_000);

const ROOT_XTAL: u32 = 0;
const ROOT_CPLL: u32 = 1;

/// Each less 1. MEM may be 200 MHz at most, and APB 100 MHz.
struct Dividers {
    cpu: u32,
    mem: u32,
    sys: u32,
    apb: u32,
}

const CPLL_DIVIDERS: Dividers = Dividers { cpu: 0, mem: 1, sys: 0, apb: 1 };
const XTAL_DIVIDERS: Dividers = Dividers { cpu: 0, mem: 0, sys: 0, apb: 0 };

const REF_DIV: u8 = 2;
const DIV: u8 = 3;
const DCUR: u8 = 6;
/// The charge pump current, with a reference divider of 1.
const DCHGP_5: u8 = 5 << 4;
/// DLREF_SEL 1, DHREF_SEL 3 and DCUR 3.
const DCUR_VALUE: u8 = 1 << 6 | 3 << 4 | 3;
const CALIBRATION_STOP: Duration = Duration::from_micros(10);
const DIV_UPDATE: u32 = 1 << 4;

/// Switches the cores from the crystal, which the boot ROM leaves them on,
/// unless they already run so.
pub(crate) fn init() {
    if LP_AON_CLKRST.hp_clk_ctrl().read().hp_root_clk_src_sel() == ROOT_CPLL
        && cpll_mhz() == CPLL_MHZ
        && dividers_are(&CPLL_DIVIDERS)
    {
        return;
    }
    PMU.imm_hp_ck_power().modify(|w| {
        w.set_tie_high_xpd_cpll(true);
        w.set_tie_high_xpd_cpll_i2c(true);
    });
    PMU.imm_hp_ck_power().modify(|w| w.set_tie_high_global_cpll_icg(true));
    if cpll_mhz() != CPLL_MHZ {
        // CPLL cannot change while the cores run from it.
        LP_AON_CLKRST.hp_clk_ctrl().modify(|w| w.set_hp_root_clk_src_sel(ROOT_XTAL));
        set_dividers(&XTAL_DIVIDERS);
        start_cpll();
    }
    set_dividers(&CPLL_DIVIDERS);
    LP_AON_CLKRST.hp_clk_ctrl().modify(|w| w.set_hp_root_clk_src_sel(ROOT_CPLL));
    unsafe { rom::ets_update_cpu_frequency(CPLL_MHZ) };
}

/// From revision 1 on, which swaps bits of the divider of revision 0.
fn cpll_mhz() -> u32 {
    let (div, ref_div) = regi2c::with(|| (regi2c::read(&CPLL, DIV), regi2c::read(&CPLL, REF_DIV) & 0xf));
    XTAL_MHZ * div as u32 / (ref_div as u32 + 1)
}

fn start_cpll() {
    HP_SYS_CLKRST.ana_pll_ctrl0().modify(|w| w.set_reg_cpu_pll_cal_stop(false));
    regi2c::with(|| {
        regi2c::write(&CPLL, REF_DIV, DCHGP_5);
        regi2c::write(&CPLL, DIV, (CPLL_MHZ / XTAL_MHZ) as u8);
        regi2c::write(&CPLL, DCUR, DCUR_VALUE);
    });
    while !HP_SYS_CLKRST.ana_pll_ctrl0().read().reg_cpu_pll_cal_end() {}
    let start = Instant::now();
    while start.elapsed() < CALIBRATION_STOP {}
    HP_SYS_CLKRST.ana_pll_ctrl0().modify(|w| w.set_reg_cpu_pll_cal_stop(true));
}

fn dividers_are(dividers: &Dividers) -> bool {
    let (root0, root1, root2) =
        (HP_SYS_CLKRST.root_clk_ctrl0().read(), HP_SYS_CLKRST.root_clk_ctrl1().read(), HP_SYS_CLKRST.root_clk_ctrl2().read());
    root0.reg_cpu_clk_div_num() == dividers.cpu
        && root1.reg_mem_clk_div_num() == dividers.mem
        && root1.reg_sys_clk_div_num() == dividers.sys
        && root2.reg_apb_clk_div_num() == dividers.apb
}

/// From APB to the cores, so that MEM and APB stay within their limits in
/// between as their dividers grow.
fn set_dividers(dividers: &Dividers) {
    HP_SYS_CLKRST.root_clk_ctrl2().modify(|w| w.set_reg_apb_clk_div_num(dividers.apb));
    update_dividers();
    HP_SYS_CLKRST.root_clk_ctrl1().modify(|w| w.set_reg_sys_clk_div_num(dividers.sys));
    update_dividers();
    HP_SYS_CLKRST.root_clk_ctrl1().modify(|w| w.set_reg_mem_clk_div_num(dividers.mem));
    update_dividers();
    HP_SYS_CLKRST.root_clk_ctrl0().modify(|w| w.set_reg_cpu_clk_div_num(dividers.cpu));
    update_dividers();
}

fn update_dividers() {
    HP_SYS_CLKRST.root_clk_ctrl0().modify(|w| w.set_reg_soc_clk_div_update(true));
    while HP_SYS_CLKRST.root_clk_ctrl0().read().0 & DIV_UPDATE != 0 {}
}

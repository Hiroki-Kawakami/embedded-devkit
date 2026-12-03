/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/lp_clkrst_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct LpClkrst {
    address: usize,
}

impl LpClkrst {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn lp_clk_conf(self) -> Reg<LpClkConf, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn lp_clk_po_en(self) -> Reg<LpClkPoEn, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn lp_clk_en(self) -> Reg<LpClkEn, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn lp_rst_en(self) -> Reg<LpRstEn, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn reset_cause(self) -> Reg<ResetCause, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn cpu_reset(self) -> Reg<CpuReset, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn fosc_cntl(self) -> Reg<FoscCntl, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn rc32k_cntl(self) -> Reg<Rc32kCntl, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn clk_to_hp(self) -> Reg<ClkToHp, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn lpmem_force(self) -> Reg<LpmemForce, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn lpperi(self) -> Reg<Lpperi, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn xtal32k(self) -> Reg<Xtal32k, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpClkConf(pub u32);

impl LpClkConf {
    pub const fn slow_clk_sel(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_slow_clk_sel(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn fast_clk_sel(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_fast_clk_sel(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn lp_peri_div_num(self) -> u32 { get(self.0, 3, 8) }
    pub const fn set_lp_peri_div_num(&mut self, value: u32) { set(&mut self.0, 3, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpClkPoEn(pub u32);

impl LpClkPoEn {
    pub const fn aon_slow_oen(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_aon_slow_oen(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn aon_fast_oen(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_aon_fast_oen(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn sosc_oen(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_sosc_oen(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn fosc_oen(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_fosc_oen(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn osc32k_oen(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_osc32k_oen(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn xtal32k_oen(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_xtal32k_oen(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn core_efuse_oen(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_core_efuse_oen(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn slow_oen(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_slow_oen(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn fast_oen(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_fast_oen(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn rng_oen(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_rng_oen(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn lpbus_oen(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_lpbus_oen(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpClkEn(pub u32);

impl LpClkEn {
    pub const fn fast_ori_gate(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_fast_ori_gate(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpRstEn(pub u32);

impl LpRstEn {
    pub const fn aon_efuse_core_reset_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_aon_efuse_core_reset_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn lp_timer_reset_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_lp_timer_reset_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn wdt_reset_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_wdt_reset_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ana_peri_reset_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ana_peri_reset_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ResetCause(pub u32);

impl ResetCause {
    pub const fn reset_cause(self) -> u32 { get(self.0, 0, 5) }
    pub const fn core0_reset_flag(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core0_reset_cause_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_core0_reset_flag_set(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_core0_reset_flag_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CpuReset(pub u32);

impl CpuReset {
    pub const fn rtc_wdt_cpu_reset_length(self) -> u32 { get(self.0, 22, 3) }
    pub const fn set_rtc_wdt_cpu_reset_length(&mut self, value: u32) { set(&mut self.0, 22, 3, value) }
    pub const fn rtc_wdt_cpu_reset_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_rtc_wdt_cpu_reset_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn cpu_stall_wait(self) -> u32 { get(self.0, 26, 5) }
    pub const fn set_cpu_stall_wait(&mut self, value: u32) { set(&mut self.0, 26, 5, value) }
    pub const fn cpu_stall_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_cpu_stall_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FoscCntl(pub u32);

impl FoscCntl {
    pub const fn fosc_dfreq(self) -> u32 { get(self.0, 22, 10) }
    pub const fn set_fosc_dfreq(&mut self, value: u32) { set(&mut self.0, 22, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Rc32kCntl(pub u32);

impl Rc32kCntl {
    pub const fn rc32k_dfreq(self) -> u32 { get(self.0, 22, 10) }
    pub const fn set_rc32k_dfreq(&mut self, value: u32) { set(&mut self.0, 22, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkToHp(pub u32);

impl ClkToHp {
    pub const fn icg_hp_xtal32k(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_icg_hp_xtal32k(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn icg_hp_sosc(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_icg_hp_sosc(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn icg_hp_osc32k(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_icg_hp_osc32k(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn icg_hp_fosc(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_icg_hp_fosc(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpmemForce(pub u32);

impl LpmemForce {
    pub const fn lpmem_clk_force_on(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lpmem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Lpperi(pub u32);

impl Lpperi {
    pub const fn lp_i2c_clk_sel(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_lp_i2c_clk_sel(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn lp_uart_clk_sel(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lp_uart_clk_sel(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Xtal32k(pub u32);

impl Xtal32k {
    pub const fn dres_xtal32k(self) -> u32 { get(self.0, 22, 3) }
    pub const fn set_dres_xtal32k(&mut self, value: u32) { set(&mut self.0, 22, 3, value) }
    pub const fn dgm_xtal32k(self) -> u32 { get(self.0, 25, 3) }
    pub const fn set_dgm_xtal32k(&mut self, value: u32) { set(&mut self.0, 25, 3, value) }
    pub const fn dbuf_xtal32k(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_dbuf_xtal32k(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn dac_xtal32k(self) -> u32 { get(self.0, 29, 3) }
    pub const fn set_dac_xtal32k(&mut self, value: u32) { set(&mut self.0, 29, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn clkrst_date(self) -> u32 { get(self.0, 0, 31) }
    pub const fn set_clkrst_date(&mut self, value: u32) { set(&mut self.0, 0, 31, value) }
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

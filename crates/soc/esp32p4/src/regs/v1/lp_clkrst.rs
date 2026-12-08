/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/lp_clkrst_reg.h of ESP-IDF v6.1.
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
    pub const fn hpcpu_reset_ctrl0(self) -> Reg<HpcpuResetCtrl0, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn hpcpu_reset_ctrl1(self) -> Reg<HpcpuResetCtrl1, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn fosc_cntl(self) -> Reg<FoscCntl, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn rc32k_cntl(self) -> Reg<Rc32kCntl, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn sosc_cntl(self) -> Reg<SoscCntl, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn clk_to_hp(self) -> Reg<ClkToHp, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn lpmem_force(self) -> Reg<LpmemForce, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn xtal32k(self) -> Reg<Xtal32k, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn mux_hpsys_reset_bypass(self) -> Reg<MuxHpsysResetBypass, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn hpsys_0_reset_bypass(self) -> Reg<Hpsys0ResetBypass, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn hpsys_apm_reset_bypass(self) -> Reg<HpsysApmResetBypass, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn hp_clk_ctrl(self) -> Reg<HpClkCtrl, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn hp_usb_clkrst_ctrl0(self) -> Reg<HpUsbClkrstCtrl0, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn hp_usb_clkrst_ctrl1(self) -> Reg<HpUsbClkrstCtrl1, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn hp_sdmmc_emac_rst_ctrl(self) -> Reg<HpSdmmcEmacRstCtrl, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpClkConf(pub u32);

impl LpClkConf {
    pub const fn slow_clk_sel(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_slow_clk_sel(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn fast_clk_sel(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_fast_clk_sel(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn lp_peri_div_num(self) -> u32 { get(self.0, 4, 6) }
    pub const fn set_lp_peri_div_num(&mut self, value: u32) { set(&mut self.0, 4, 6, value) }
    pub const fn ana_sel_ref_pll8m(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ana_sel_ref_pll8m(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpClkPoEn(pub u32);

impl LpClkPoEn {
    pub const fn clk_core_efuse_oen(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_core_efuse_oen(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn clk_lp_bus_oen(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_clk_lp_bus_oen(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn clk_aon_slow_oen(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_clk_aon_slow_oen(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn clk_aon_fast_oen(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_clk_aon_fast_oen(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn clk_slow_oen(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_clk_slow_oen(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn clk_fast_oen(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_clk_fast_oen(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn clk_fosc_oen(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_clk_fosc_oen(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn clk_rc32k_oen(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_clk_rc32k_oen(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn clk_sxtal_oen(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_clk_sxtal_oen(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn clk_sosc_oen(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_clk_sosc_oen(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpClkEn(pub u32);

impl LpClkEn {
    pub const fn lp_rtc_xtal_force_on(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_lp_rtc_xtal_force_on(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn ck_en_lp_ram(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_ck_en_lp_ram(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn etm_event_tick_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_etm_event_tick_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn pll8m_clk_force_on(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_pll8m_clk_force_on(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn xtal_clk_force_on(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_xtal_clk_force_on(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn fosc_clk_force_on(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_fosc_clk_force_on(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpRstEn(pub u32);

impl LpRstEn {
    pub const fn rst_en_lp_huk(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_rst_en_lp_huk(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn rst_en_lp_anaperi(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_rst_en_lp_anaperi(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn rst_en_lp_wdt(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_rst_en_lp_wdt(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn rst_en_lp_timer(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_rst_en_lp_timer(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn rst_en_lp_rtc(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_rst_en_lp_rtc(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn rst_en_lp_mailbox(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_rst_en_lp_mailbox(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn rst_en_lp_aonefusereg(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_rst_en_lp_aonefusereg(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn rst_en_lp_ram(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_rst_en_lp_ram(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ResetCause(pub u32);

impl ResetCause {
    pub const fn lpcore_reset_cause(self) -> u32 { get(self.0, 0, 6) }
    pub const fn lpcore_reset_flag(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn hpcore0_reset_cause(self) -> u32 { get(self.0, 7, 6) }
    pub const fn hpcore0_reset_flag(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn hpcore1_reset_cause(self) -> u32 { get(self.0, 14, 6) }
    pub const fn hpcore1_reset_flag(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn lpcore_reset_cause_pmu_lp_cpu_mask(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_lpcore_reset_cause_pmu_lp_cpu_mask(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_lpcore_reset_cause_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_lpcore_reset_flag_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_hpcore0_reset_cause_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_hpcore0_reset_flag_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_hpcore1_reset_cause_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_hpcore1_reset_flag_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpcpuResetCtrl0(pub u32);

impl HpcpuResetCtrl0 {
    pub const fn hpcore0_lockup_reset_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_hpcore0_lockup_reset_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn lp_wdt_hpcore0_reset_length(self) -> u32 { get(self.0, 1, 3) }
    pub const fn set_lp_wdt_hpcore0_reset_length(&mut self, value: u32) { set(&mut self.0, 1, 3, value) }
    pub const fn lp_wdt_hpcore0_reset_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_lp_wdt_hpcore0_reset_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn hpcore0_stall_wait(self) -> u32 { get(self.0, 5, 7) }
    pub const fn set_hpcore0_stall_wait(&mut self, value: u32) { set(&mut self.0, 5, 7, value) }
    pub const fn hpcore0_stall_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_hpcore0_stall_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_hpcore0_sw_reset(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn hpcore0_ocd_halt_on_reset(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_hpcore0_ocd_halt_on_reset(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn hpcore0_stat_vector_sel(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_hpcore0_stat_vector_sel(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn hpcore1_lockup_reset_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_hpcore1_lockup_reset_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn lp_wdt_hpcore1_reset_length(self) -> u32 { get(self.0, 17, 3) }
    pub const fn set_lp_wdt_hpcore1_reset_length(&mut self, value: u32) { set(&mut self.0, 17, 3, value) }
    pub const fn lp_wdt_hpcore1_reset_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_lp_wdt_hpcore1_reset_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn hpcore1_stall_wait(self) -> u32 { get(self.0, 21, 7) }
    pub const fn set_hpcore1_stall_wait(&mut self, value: u32) { set(&mut self.0, 21, 7, value) }
    pub const fn hpcore1_stall_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_hpcore1_stall_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_hpcore1_sw_reset(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn hpcore1_ocd_halt_on_reset(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_hpcore1_ocd_halt_on_reset(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn hpcore1_stat_vector_sel(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_hpcore1_stat_vector_sel(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpcpuResetCtrl1(pub u32);

impl HpcpuResetCtrl1 {
    pub const fn hpcore0_sw_stall_code(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_hpcore0_sw_stall_code(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn hpcore1_sw_stall_code(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_hpcore1_sw_stall_code(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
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
    pub const fn rc32k_dfreq(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rc32k_dfreq(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SoscCntl(pub u32);

impl SoscCntl {
    pub const fn sosc_dfreq(self) -> u32 { get(self.0, 22, 10) }
    pub const fn set_sosc_dfreq(&mut self, value: u32) { set(&mut self.0, 22, 10, value) }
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
pub struct MuxHpsysResetBypass(pub u32);

impl MuxHpsysResetBypass {
    pub const fn mux_hpsys_reset_bypass(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_mux_hpsys_reset_bypass(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Hpsys0ResetBypass(pub u32);

impl Hpsys0ResetBypass {
    pub const fn hpsys_0_reset_bypass(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_hpsys_0_reset_bypass(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpsysApmResetBypass(pub u32);

impl HpsysApmResetBypass {
    pub const fn hpsys_apm_reset_bypass(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_hpsys_apm_reset_bypass(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpClkCtrl(pub u32);

impl HpClkCtrl {
    pub const fn hp_root_clk_src_sel(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_hp_root_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn hp_root_clk_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_hp_root_clk_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn hp_pad_parlio_tx_clk_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_hp_pad_parlio_tx_clk_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn hp_pad_parlio_rx_clk_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_hp_pad_parlio_rx_clk_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn hp_pad_uart4_slp_clk_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_hp_pad_uart4_slp_clk_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn hp_pad_uart3_slp_clk_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_hp_pad_uart3_slp_clk_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn hp_pad_uart2_slp_clk_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_hp_pad_uart2_slp_clk_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn hp_pad_uart1_slp_clk_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_hp_pad_uart1_slp_clk_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn hp_pad_uart0_slp_clk_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_hp_pad_uart0_slp_clk_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn hp_pad_i2s2_mclk_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_hp_pad_i2s2_mclk_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn hp_pad_i2s1_mclk_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_hp_pad_i2s1_mclk_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn hp_pad_i2s0_mclk_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_hp_pad_i2s0_mclk_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn hp_pad_emac_tx_clk_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_hp_pad_emac_tx_clk_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn hp_pad_emac_rx_clk_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_hp_pad_emac_rx_clk_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn hp_pad_emac_txrx_clk_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_hp_pad_emac_txrx_clk_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn hp_xtal_32k_clk_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_hp_xtal_32k_clk_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn hp_rc_32k_clk_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_hp_rc_32k_clk_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn hp_sosc_150k_clk_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_hp_sosc_150k_clk_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn hp_pll_8m_clk_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_hp_pll_8m_clk_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn hp_audio_pll_clk_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_hp_audio_pll_clk_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn hp_sdio_pll2_clk_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_hp_sdio_pll2_clk_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn hp_sdio_pll1_clk_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_hp_sdio_pll1_clk_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn hp_sdio_pll0_clk_en(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_hp_sdio_pll0_clk_en(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn hp_fosc_20m_clk_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_hp_fosc_20m_clk_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn hp_xtal_40m_clk_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_hp_xtal_40m_clk_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn hp_cpll_400m_clk_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_hp_cpll_400m_clk_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn hp_spll_480m_clk_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_hp_spll_480m_clk_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn hp_mpll_500m_clk_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_hp_mpll_500m_clk_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpUsbClkrstCtrl0(pub u32);

impl HpUsbClkrstCtrl0 {
    pub const fn usb_otg20_sleep_mode(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_usb_otg20_sleep_mode(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn usb_otg20_bk_sys_clk_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_usb_otg20_bk_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn usb_otg11_sleep_mode(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_usb_otg11_sleep_mode(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn usb_otg11_bk_sys_clk_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_usb_otg11_bk_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn usb_otg11_48m_clk_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_usb_otg11_48m_clk_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn usb_device_48m_clk_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_usb_device_48m_clk_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn usb_48m_div_num(self) -> u32 { get(self.0, 6, 8) }
    pub const fn set_usb_48m_div_num(&mut self, value: u32) { set(&mut self.0, 6, 8, value) }
    pub const fn usb_25m_div_num(self) -> u32 { get(self.0, 14, 8) }
    pub const fn set_usb_25m_div_num(&mut self, value: u32) { set(&mut self.0, 14, 8, value) }
    pub const fn usb_12m_div_num(self) -> u32 { get(self.0, 22, 8) }
    pub const fn set_usb_12m_div_num(&mut self, value: u32) { set(&mut self.0, 22, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpUsbClkrstCtrl1(pub u32);

impl HpUsbClkrstCtrl1 {
    pub const fn rst_en_usb_otg20_adp(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rst_en_usb_otg20_adp(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rst_en_usb_otg20_phy(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rst_en_usb_otg20_phy(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rst_en_usb_otg20(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rst_en_usb_otg20(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn rst_en_usb_otg11(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_rst_en_usb_otg11(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn rst_en_usb_device(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_rst_en_usb_device(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn usb_otg20_phyref_clk_src_sel(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_usb_otg20_phyref_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
    pub const fn usb_otg20_phyref_clk_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_usb_otg20_phyref_clk_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn usb_otg20_ulpi_clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_usb_otg20_ulpi_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSdmmcEmacRstCtrl(pub u32);

impl HpSdmmcEmacRstCtrl {
    pub const fn rst_en_sdmmc(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_rst_en_sdmmc(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn force_norst_sdmmc(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_force_norst_sdmmc(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn rst_en_emac(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_rst_en_emac(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn force_norst_emac(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_force_norst_emac(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

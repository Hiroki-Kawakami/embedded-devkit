/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/adc_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Adc {
    address: usize,
}

impl Adc {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn ctrl_reg(self) -> Reg<CtrlReg, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn ctrl2(self) -> Reg<Ctrl2, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn filter_ctrl1(self) -> Reg<FilterCtrl1, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn sar1_patt_tab(self, n: usize) -> Reg<Sar1PattTab, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x18 + (n - 1) * 0x4) } }
    pub const fn sar2_patt_tab(self, n: usize) -> Reg<Sar2PattTab, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x28 + (n - 1) * 0x4) } }
    pub const fn arb_ctrl(self) -> Reg<ArbCtrl, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn filter_ctrl0(self) -> Reg<FilterCtrl0, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn sar_data_status(self, n: usize) -> Reg<SarDataStatus, R> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x40 + (n - 1) * 0x24) } }
    pub const fn thres_ctrl(self, n: usize) -> Reg<ThresCtrl, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x44 + n * 0x4) } }
    pub const fn thres_ctrl2(self) -> Reg<ThresCtrl2, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn dma_conf(self) -> Reg<DmaConf, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn cali(self) -> Reg<Cali, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn rnd_eco_low(self) -> Reg<RndEcoLow, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn rnd_eco_high(self) -> Reg<RndEcoHigh, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn rnd_eco_cs(self) -> Reg<RndEcoCs, RW> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn ctrl_date(self) -> Reg<CtrlDate, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CtrlReg(pub u32);

impl CtrlReg {
    pub const fn start_force(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_start_force(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn start(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_start(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn work_mode(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_work_mode(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn sar_sel(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_sar_sel(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn sar_clk_gated(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_sar_clk_gated(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn sar_clk_div(self) -> u32 { get(self.0, 6, 8) }
    pub const fn set_sar_clk_div(&mut self, value: u32) { set(&mut self.0, 6, 8, value) }
    pub const fn sar1_patt_len(self) -> u32 { get(self.0, 14, 4) }
    pub const fn set_sar1_patt_len(&mut self, value: u32) { set(&mut self.0, 14, 4, value) }
    pub const fn sar2_patt_len(self) -> u32 { get(self.0, 18, 4) }
    pub const fn set_sar2_patt_len(&mut self, value: u32) { set(&mut self.0, 18, 4, value) }
    pub const fn sar1_patt_p_clear(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_sar1_patt_p_clear(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn sar2_patt_p_clear(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_sar2_patt_p_clear(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn data_sar_sel(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_data_sar_sel(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn data_to_i2s(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_data_to_i2s(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn xpd_sar1_force(self) -> u32 { get(self.0, 26, 2) }
    pub const fn set_xpd_sar1_force(&mut self, value: u32) { set(&mut self.0, 26, 2, value) }
    pub const fn xpd_sar2_force(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_xpd_sar2_force(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
    pub const fn wait_arb_cycle(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_wait_arb_cycle(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctrl2(pub u32);

impl Ctrl2 {
    pub const fn meas_num_limit(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_meas_num_limit(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn max_meas_num(self) -> u32 { get(self.0, 1, 8) }
    pub const fn set_max_meas_num(&mut self, value: u32) { set(&mut self.0, 1, 8, value) }
    pub const fn sar1_inv(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_sar1_inv(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn sar2_inv(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_sar2_inv(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn timer_sel(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_timer_sel(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn timer_target(self) -> u32 { get(self.0, 12, 12) }
    pub const fn set_timer_target(&mut self, value: u32) { set(&mut self.0, 12, 12, value) }
    pub const fn timer_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_timer_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FilterCtrl1(pub u32);

impl FilterCtrl1 {
    pub const fn filter_factor1(self) -> u32 { get(self.0, 26, 3) }
    pub const fn set_filter_factor1(&mut self, value: u32) { set(&mut self.0, 26, 3, value) }
    pub const fn filter_factor0(self) -> u32 { get(self.0, 29, 3) }
    pub const fn set_filter_factor0(&mut self, value: u32) { set(&mut self.0, 29, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Sar1PattTab(pub u32);

impl Sar1PattTab {
    pub const fn sar1_patt_tab(self) -> u32 { get(self.0, 0, 24) }
    pub const fn set_sar1_patt_tab(&mut self, value: u32) { set(&mut self.0, 0, 24, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Sar2PattTab(pub u32);

impl Sar2PattTab {
    pub const fn sar2_patt_tab(self) -> u32 { get(self.0, 0, 24) }
    pub const fn set_sar2_patt_tab(&mut self, value: u32) { set(&mut self.0, 0, 24, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ArbCtrl(pub u32);

impl ArbCtrl {
    pub const fn arb_apb_force(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_arb_apb_force(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn arb_rtc_force(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_arb_rtc_force(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn arb_wifi_force(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_arb_wifi_force(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn arb_grant_force(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_arb_grant_force(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn arb_apb_priority(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_arb_apb_priority(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn arb_rtc_priority(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_arb_rtc_priority(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn arb_wifi_priority(self) -> u32 { get(self.0, 10, 2) }
    pub const fn set_arb_wifi_priority(&mut self, value: u32) { set(&mut self.0, 10, 2, value) }
    pub const fn arb_fix_priority(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_arb_fix_priority(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FilterCtrl0(pub u32);

impl FilterCtrl0 {
    pub const fn filter_channel1(self) -> u32 { get(self.0, 14, 5) }
    pub const fn set_filter_channel1(&mut self, value: u32) { set(&mut self.0, 14, 5, value) }
    pub const fn filter_channel0(self) -> u32 { get(self.0, 19, 5) }
    pub const fn set_filter_channel0(&mut self, value: u32) { set(&mut self.0, 19, 5, value) }
    pub const fn filter_reset(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_filter_reset(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SarDataStatus(pub u32);

impl SarDataStatus {
    pub const fn apb_saradc_data(self) -> u32 { get(self.0, 0, 17) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ThresCtrl(pub u32);

impl ThresCtrl {
    pub const fn thres_channel(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_thres_channel(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn thres_high(self) -> u32 { get(self.0, 5, 13) }
    pub const fn set_thres_high(&mut self, value: u32) { set(&mut self.0, 5, 13, value) }
    pub const fn thres_low(self) -> u32 { get(self.0, 18, 13) }
    pub const fn set_thres_low(&mut self, value: u32) { set(&mut self.0, 18, 13, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ThresCtrl2(pub u32);

impl ThresCtrl2 {
    pub const fn thres_all_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_thres_all_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn thres3_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_thres3_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn thres2_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_thres2_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn thres1_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_thres1_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn thres0_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_thres0_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn thres1_low_int_ena(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_thres1_low_int_ena(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn thres0_low_int_ena(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_thres0_low_int_ena(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn thres1_high_int_ena(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_thres1_high_int_ena(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn thres0_high_int_ena(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_thres0_high_int_ena(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn sar2_done_int_ena(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_sar2_done_int_ena(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn sar1_done_int_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_sar1_done_int_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn thres1_low_int_raw(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_thres1_low_int_raw(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn thres0_low_int_raw(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_thres0_low_int_raw(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn thres1_high_int_raw(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_thres1_high_int_raw(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn thres0_high_int_raw(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_thres0_high_int_raw(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn sar2_done_int_raw(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_sar2_done_int_raw(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn sar1_done_int_raw(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_sar1_done_int_raw(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn thres1_low_int_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn thres0_low_int_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn thres1_high_int_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn thres0_high_int_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn apb_saradc2_done_int_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn apb_saradc1_done_int_st(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_thres1_low_int_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_thres0_low_int_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_thres1_high_int_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_thres0_high_int_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_apb_saradc2_done_int_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_apb_saradc1_done_int_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaConf(pub u32);

impl DmaConf {
    pub const fn apb_adc_eof_num(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_apb_adc_eof_num(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn apb_adc_reset_fsm(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_apb_adc_reset_fsm(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn apb_adc_trans(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_apb_adc_trans(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cali(pub u32);

impl Cali {
    pub const fn cali_cfg(self) -> u32 { get(self.0, 0, 17) }
    pub const fn set_cali_cfg(&mut self, value: u32) { set(&mut self.0, 0, 17, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RndEcoLow(pub u32);

impl RndEcoLow {
    pub const fn rnd_eco_low(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rnd_eco_low(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RndEcoHigh(pub u32);

impl RndEcoHigh {
    pub const fn rnd_eco_high(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rnd_eco_high(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RndEcoCs(pub u32);

impl RndEcoCs {
    pub const fn rnd_eco_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rnd_eco_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rnd_eco_result(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CtrlDate(pub u32);

impl CtrlDate {
    pub const fn ctrl_date(self) -> u32 { get(self.0, 0, 31) }
    pub const fn set_ctrl_date(&mut self, value: u32) { set(&mut self.0, 0, 31, value) }
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

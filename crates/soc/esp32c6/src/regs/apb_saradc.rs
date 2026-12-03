/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/apb_saradc_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct ApbSaradc {
    address: usize,
}

impl ApbSaradc {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn saradc_ctrl(self) -> Reg<SaradcCtrl, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn saradc_ctrl2(self) -> Reg<SaradcCtrl2, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn saradc_filter_ctrl1(self) -> Reg<SaradcFilterCtrl1, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn saradc_fsm_wait(self) -> Reg<SaradcFsmWait, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn saradc_sar_status(self, n: usize) -> Reg<SaradcSarStatus, R> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x10 + (n - 1) * 0x4) } }
    pub const fn saradc_sar_patt_tab(self, n: usize) -> Reg<SaradcSarPattTab, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x18 + (n - 1) * 0x4) } }
    pub const fn saradc_onetime_sample(self) -> Reg<SaradcOnetimeSample, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn saradc_arb_ctrl(self) -> Reg<SaradcArbCtrl, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn saradc_filter_ctrl0(self) -> Reg<SaradcFilterCtrl0, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn saradc_sardata_status(self, n: usize) -> Reg<SaradcSardataStatus, R> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x2c + (n - 1) * 0x4) } }
    pub const fn saradc_thres_ctrl(self, n: usize) -> Reg<SaradcThresCtrl, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x34 + n * 0x4) } }
    pub const fn saradc_thres_ctrl2(self) -> Reg<SaradcThresCtrl2, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn saradc_int_ena(self) -> Reg<SaradcIntEna, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn saradc_int_raw(self) -> Reg<SaradcIntRaw, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn saradc_int_st(self) -> Reg<SaradcIntSt, R> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn saradc_int_clr(self) -> Reg<SaradcIntClr, W> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn saradc_dma_conf(self) -> Reg<SaradcDmaConf, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn saradc_clkm_conf(self) -> Reg<SaradcClkmConf, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn saradc_apb_tsens_ctrl(self) -> Reg<SaradcApbTsensCtrl, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn saradc_tsens_ctrl2(self) -> Reg<SaradcTsensCtrl2, RW> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn saradc_cali(self) -> Reg<SaradcCali, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn tsens_wake(self) -> Reg<TsensWake, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn tsens_sample(self) -> Reg<TsensSample, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn saradc_ctrl_date(self) -> Reg<SaradcCtrlDate, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcCtrl(pub u32);

impl SaradcCtrl {
    pub const fn saradc_saradc_start_force(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_saradc_saradc_start_force(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn saradc_saradc_start(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_saradc_saradc_start(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn saradc_saradc_sar_clk_gated(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_saradc_saradc_sar_clk_gated(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn saradc_saradc_sar_clk_div(self) -> u32 { get(self.0, 7, 8) }
    pub const fn set_saradc_saradc_sar_clk_div(&mut self, value: u32) { set(&mut self.0, 7, 8, value) }
    pub const fn saradc_saradc_sar_patt_len(self) -> u32 { get(self.0, 15, 3) }
    pub const fn set_saradc_saradc_sar_patt_len(&mut self, value: u32) { set(&mut self.0, 15, 3, value) }
    pub const fn saradc_saradc_sar_patt_p_clear(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_saradc_saradc_sar_patt_p_clear(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn saradc_saradc_xpd_sar_force(self) -> u32 { get(self.0, 27, 2) }
    pub const fn set_saradc_saradc_xpd_sar_force(&mut self, value: u32) { set(&mut self.0, 27, 2, value) }
    pub const fn saradc_saradc2_pwdet_drv(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_saradc_saradc2_pwdet_drv(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn saradc_saradc_wait_arb_cycle(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_saradc_saradc_wait_arb_cycle(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcCtrl2(pub u32);

impl SaradcCtrl2 {
    pub const fn saradc_saradc_meas_num_limit(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_saradc_saradc_meas_num_limit(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn saradc_saradc_max_meas_num(self) -> u32 { get(self.0, 1, 8) }
    pub const fn set_saradc_saradc_max_meas_num(&mut self, value: u32) { set(&mut self.0, 1, 8, value) }
    pub const fn saradc_saradc_sar1_inv(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_saradc_saradc_sar1_inv(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn saradc_saradc_sar2_inv(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_saradc_saradc_sar2_inv(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn saradc_saradc_timer_target(self) -> u32 { get(self.0, 12, 12) }
    pub const fn set_saradc_saradc_timer_target(&mut self, value: u32) { set(&mut self.0, 12, 12, value) }
    pub const fn saradc_saradc_timer_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_saradc_saradc_timer_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcFilterCtrl1(pub u32);

impl SaradcFilterCtrl1 {
    pub const fn saradc_apb_saradc_filter_factor1(self) -> u32 { get(self.0, 26, 3) }
    pub const fn set_saradc_apb_saradc_filter_factor1(&mut self, value: u32) { set(&mut self.0, 26, 3, value) }
    pub const fn saradc_apb_saradc_filter_factor0(self) -> u32 { get(self.0, 29, 3) }
    pub const fn set_saradc_apb_saradc_filter_factor0(&mut self, value: u32) { set(&mut self.0, 29, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcFsmWait(pub u32);

impl SaradcFsmWait {
    pub const fn saradc_saradc_xpd_wait(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_saradc_saradc_xpd_wait(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn saradc_saradc_rstb_wait(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_saradc_saradc_rstb_wait(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn saradc_saradc_standby_wait(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_saradc_saradc_standby_wait(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcSarStatus(pub u32);

impl SaradcSarStatus {
    pub const fn saradc_saradc_sar_status(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcSarPattTab(pub u32);

impl SaradcSarPattTab {
    pub const fn saradc_saradc_sar_patt_tab(self) -> u32 { get(self.0, 0, 24) }
    pub const fn set_saradc_saradc_sar_patt_tab(&mut self, value: u32) { set(&mut self.0, 0, 24, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcOnetimeSample(pub u32);

impl SaradcOnetimeSample {
    pub const fn saradc_saradc_onetime_atten(self) -> u32 { get(self.0, 23, 2) }
    pub const fn set_saradc_saradc_onetime_atten(&mut self, value: u32) { set(&mut self.0, 23, 2, value) }
    pub const fn saradc_saradc_onetime_channel(self) -> u32 { get(self.0, 25, 4) }
    pub const fn set_saradc_saradc_onetime_channel(&mut self, value: u32) { set(&mut self.0, 25, 4, value) }
    pub const fn saradc_saradc_onetime_start(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_saradc_saradc_onetime_start(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn saradc_saradc2_onetime_sample(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_saradc_saradc2_onetime_sample(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn saradc_saradc1_onetime_sample(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_saradc_saradc1_onetime_sample(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcArbCtrl(pub u32);

impl SaradcArbCtrl {
    pub const fn saradc_adc_arb_apb_force(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_saradc_adc_arb_apb_force(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn saradc_adc_arb_rtc_force(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_saradc_adc_arb_rtc_force(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn saradc_adc_arb_wifi_force(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_saradc_adc_arb_wifi_force(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn saradc_adc_arb_grant_force(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_saradc_adc_arb_grant_force(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn saradc_adc_arb_apb_priority(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_saradc_adc_arb_apb_priority(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn saradc_adc_arb_rtc_priority(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_saradc_adc_arb_rtc_priority(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn saradc_adc_arb_wifi_priority(self) -> u32 { get(self.0, 10, 2) }
    pub const fn set_saradc_adc_arb_wifi_priority(&mut self, value: u32) { set(&mut self.0, 10, 2, value) }
    pub const fn saradc_adc_arb_fix_priority(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_saradc_adc_arb_fix_priority(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcFilterCtrl0(pub u32);

impl SaradcFilterCtrl0 {
    pub const fn saradc_apb_saradc_filter_channel1(self) -> u32 { get(self.0, 18, 4) }
    pub const fn set_saradc_apb_saradc_filter_channel1(&mut self, value: u32) { set(&mut self.0, 18, 4, value) }
    pub const fn saradc_apb_saradc_filter_channel0(self) -> u32 { get(self.0, 22, 4) }
    pub const fn set_saradc_apb_saradc_filter_channel0(&mut self, value: u32) { set(&mut self.0, 22, 4, value) }
    pub const fn saradc_apb_saradc_filter_reset(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_saradc_apb_saradc_filter_reset(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcSardataStatus(pub u32);

impl SaradcSardataStatus {
    pub const fn saradc_apb_saradc_data(self) -> u32 { get(self.0, 0, 17) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcThresCtrl(pub u32);

impl SaradcThresCtrl {
    pub const fn saradc_apb_saradc_thres_channel(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_saradc_apb_saradc_thres_channel(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn saradc_apb_saradc_thres_high(self) -> u32 { get(self.0, 5, 13) }
    pub const fn set_saradc_apb_saradc_thres_high(&mut self, value: u32) { set(&mut self.0, 5, 13, value) }
    pub const fn saradc_apb_saradc_thres_low(self) -> u32 { get(self.0, 18, 13) }
    pub const fn set_saradc_apb_saradc_thres_low(&mut self, value: u32) { set(&mut self.0, 18, 13, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcThresCtrl2(pub u32);

impl SaradcThresCtrl2 {
    pub const fn saradc_apb_saradc_thres_all_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_saradc_apb_saradc_thres_all_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn saradc_apb_saradc_thres1_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_saradc_apb_saradc_thres1_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn saradc_apb_saradc_thres0_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_saradc_apb_saradc_thres0_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcIntEna(pub u32);

impl SaradcIntEna {
    pub const fn saradc_apb_saradc_tsens_int_ena(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_saradc_apb_saradc_tsens_int_ena(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn saradc_apb_saradc_thres1_low_int_ena(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_saradc_apb_saradc_thres1_low_int_ena(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn saradc_apb_saradc_thres0_low_int_ena(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_saradc_apb_saradc_thres0_low_int_ena(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn saradc_apb_saradc_thres1_high_int_ena(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_saradc_apb_saradc_thres1_high_int_ena(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn saradc_apb_saradc_thres0_high_int_ena(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_saradc_apb_saradc_thres0_high_int_ena(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn saradc_apb_saradc2_done_int_ena(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_saradc_apb_saradc2_done_int_ena(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn saradc_apb_saradc1_done_int_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_saradc_apb_saradc1_done_int_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcIntRaw(pub u32);

impl SaradcIntRaw {
    pub const fn saradc_apb_saradc_tsens_int_raw(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_saradc_apb_saradc_tsens_int_raw(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn saradc_apb_saradc_thres1_low_int_raw(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_saradc_apb_saradc_thres1_low_int_raw(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn saradc_apb_saradc_thres0_low_int_raw(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_saradc_apb_saradc_thres0_low_int_raw(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn saradc_apb_saradc_thres1_high_int_raw(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_saradc_apb_saradc_thres1_high_int_raw(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn saradc_apb_saradc_thres0_high_int_raw(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_saradc_apb_saradc_thres0_high_int_raw(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn saradc_apb_saradc2_done_int_raw(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_saradc_apb_saradc2_done_int_raw(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn saradc_apb_saradc1_done_int_raw(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_saradc_apb_saradc1_done_int_raw(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcIntSt(pub u32);

impl SaradcIntSt {
    pub const fn saradc_apb_saradc_tsens_int_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn saradc_apb_saradc_thres1_low_int_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn saradc_apb_saradc_thres0_low_int_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn saradc_apb_saradc_thres1_high_int_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn saradc_apb_saradc_thres0_high_int_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn saradc_apb_saradc2_done_int_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn saradc_apb_saradc1_done_int_st(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcIntClr(pub u32);

impl SaradcIntClr {
    pub const fn set_saradc_apb_saradc_tsens_int_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_saradc_apb_saradc_thres1_low_int_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_saradc_apb_saradc_thres0_low_int_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_saradc_apb_saradc_thres1_high_int_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_saradc_apb_saradc_thres0_high_int_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_saradc_apb_saradc2_done_int_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_saradc_apb_saradc1_done_int_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcDmaConf(pub u32);

impl SaradcDmaConf {
    pub const fn saradc_apb_adc_eof_num(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_saradc_apb_adc_eof_num(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn saradc_apb_adc_reset_fsm(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_saradc_apb_adc_reset_fsm(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn saradc_apb_adc_trans(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_saradc_apb_adc_trans(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcClkmConf(pub u32);

impl SaradcClkmConf {
    pub const fn saradc_clkm_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_saradc_clkm_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn saradc_clkm_div_b(self) -> u32 { get(self.0, 8, 6) }
    pub const fn set_saradc_clkm_div_b(&mut self, value: u32) { set(&mut self.0, 8, 6, value) }
    pub const fn saradc_clkm_div_a(self) -> u32 { get(self.0, 14, 6) }
    pub const fn set_saradc_clkm_div_a(&mut self, value: u32) { set(&mut self.0, 14, 6, value) }
    pub const fn saradc_clk_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_saradc_clk_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn saradc_clk_sel(self) -> u32 { get(self.0, 21, 2) }
    pub const fn set_saradc_clk_sel(&mut self, value: u32) { set(&mut self.0, 21, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcApbTsensCtrl(pub u32);

impl SaradcApbTsensCtrl {
    pub const fn saradc_tsens_out(self) -> u32 { get(self.0, 0, 8) }
    pub const fn saradc_tsens_in_inv(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_saradc_tsens_in_inv(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn saradc_tsens_clk_div(self) -> u32 { get(self.0, 14, 8) }
    pub const fn set_saradc_tsens_clk_div(&mut self, value: u32) { set(&mut self.0, 14, 8, value) }
    pub const fn saradc_tsens_pu(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_saradc_tsens_pu(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcTsensCtrl2(pub u32);

impl SaradcTsensCtrl2 {
    pub const fn saradc_tsens_xpd_wait(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_saradc_tsens_xpd_wait(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn saradc_tsens_xpd_force(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_saradc_tsens_xpd_force(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn saradc_tsens_clk_inv(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_saradc_tsens_clk_inv(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn saradc_tsens_clk_sel(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_saradc_tsens_clk_sel(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcCali(pub u32);

impl SaradcCali {
    pub const fn saradc_apb_saradc_cali_cfg(self) -> u32 { get(self.0, 0, 17) }
    pub const fn set_saradc_apb_saradc_cali_cfg(&mut self, value: u32) { set(&mut self.0, 0, 17, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TsensWake(pub u32);

impl TsensWake {
    pub const fn saradc_wakeup_th_low(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_saradc_wakeup_th_low(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn saradc_wakeup_th_high(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_saradc_wakeup_th_high(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn saradc_wakeup_over_upper_th(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn saradc_wakeup_mode(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_saradc_wakeup_mode(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn saradc_wakeup_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_saradc_wakeup_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TsensSample(pub u32);

impl TsensSample {
    pub const fn saradc_tsens_sample_rate(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_saradc_tsens_sample_rate(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn saradc_tsens_sample_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_saradc_tsens_sample_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcCtrlDate(pub u32);

impl SaradcCtrlDate {
    pub const fn saradc_date(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_saradc_date(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

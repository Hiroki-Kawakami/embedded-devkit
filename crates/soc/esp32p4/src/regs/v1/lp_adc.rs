/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/lp_adc_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct LpAdc {
    address: usize,
}

impl LpAdc {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn reader1_ctrl(self) -> Reg<Reader1Ctrl, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn meas_ctrl2(self, n: usize) -> Reg<MeasCtrl2, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0xc + (n - 1) * 0x24) } }
    pub const fn meas1_mux(self) -> Reg<Meas1Mux, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn atten(self, n: usize) -> Reg<Atten, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x14 + (n - 1) * 0x24) } }
    pub const fn reader2_ctrl(self) -> Reg<Reader2Ctrl, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn meas2_ctrl1(self) -> Reg<Meas2Ctrl1, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn meas2_mux(self) -> Reg<Meas2Mux, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn force_wpd_sar(self) -> Reg<ForceWpdSar, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn cocpu_int_raw(self) -> Reg<CocpuIntRaw, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn int_ena_w1ts(self) -> Reg<IntEnaW1ts, W> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn int_ena_w1tc(self) -> Reg<IntEnaW1tc, W> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn wakeup(self, n: usize) -> Reg<Wakeup, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x60 + (n - 1) * 0x4) } }
    pub const fn wakeup_sel(self) -> Reg<WakeupSel, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn sar_hw_wakeup(self, n: usize) -> Reg<SarHwWakeup, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x6c + (n - 1) * 0x4) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Reader1Ctrl(pub u32);

impl Reader1Ctrl {
    pub const fn sar1_clk_div(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_sar1_clk_div(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn sar1_data_inv(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_sar1_data_inv(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn sar1_int_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_sar1_int_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn sar1_en_pad_force_enable(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_sar1_en_pad_force_enable(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MeasCtrl2(pub u32);

impl MeasCtrl2 {
    pub const fn meas_data_sar(self) -> u32 { get(self.0, 0, 16) }
    pub const fn meas_done_sar(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn meas_start_sar(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_meas_start_sar(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn meas_start_force(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_meas_start_force(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn sar_en_pad(self) -> u32 { get(self.0, 19, 12) }
    pub const fn set_sar_en_pad(&mut self, value: u32) { set(&mut self.0, 19, 12, value) }
    pub const fn sar_en_pad_force(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_sar_en_pad_force(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Meas1Mux(pub u32);

impl Meas1Mux {
    pub const fn sar1_dig_force(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_sar1_dig_force(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Atten(pub u32);

impl Atten {
    pub const fn sar_atten(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_sar_atten(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Reader2Ctrl(pub u32);

impl Reader2Ctrl {
    pub const fn sar2_clk_div(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_sar2_clk_div(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn sar2_wait_arb_cycle(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_sar2_wait_arb_cycle(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn sar2_en_pad_force_enable(self) -> u32 { get(self.0, 27, 2) }
    pub const fn set_sar2_en_pad_force_enable(&mut self, value: u32) { set(&mut self.0, 27, 2, value) }
    pub const fn sar2_data_inv(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_sar2_data_inv(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn sar2_int_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_sar2_int_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Meas2Ctrl1(pub u32);

impl Meas2Ctrl1 {
    pub const fn sar2_cntl_state(self) -> u32 { get(self.0, 0, 3) }
    pub const fn sar2_pwdet_cal_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sar2_pwdet_cal_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn sar2_pkdet_cal_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_sar2_pkdet_cal_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn sar2_en_test(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_sar2_en_test(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Meas2Mux(pub u32);

impl Meas2Mux {
    pub const fn sar2_pwdet_cct(self) -> u32 { get(self.0, 28, 3) }
    pub const fn set_sar2_pwdet_cct(&mut self, value: u32) { set(&mut self.0, 28, 3, value) }
    pub const fn sar2_rtc_force(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_sar2_rtc_force(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ForceWpdSar(pub u32);

impl ForceWpdSar {
    pub const fn force_xpd_sar1(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_force_xpd_sar1(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn force_xpd_sar2(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_force_xpd_sar2(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CocpuIntRaw(pub u32);

impl CocpuIntRaw {
    pub const fn cocpu_saradc1_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cocpu_saradc1_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn cocpu_saradc2_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_cocpu_saradc2_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn cocpu_saradc1_error_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_cocpu_saradc1_error_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn cocpu_saradc2_error_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_cocpu_saradc2_error_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn cocpu_saradc1_wake_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_cocpu_saradc1_wake_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn cocpu_saradc2_wake_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_cocpu_saradc2_wake_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn cocpu_saradc1_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cocpu_saradc1_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn cocpu_saradc2_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_cocpu_saradc2_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn cocpu_saradc1_error_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_cocpu_saradc1_error_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn cocpu_saradc2_error_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_cocpu_saradc2_error_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn cocpu_saradc1_wake_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_cocpu_saradc1_wake_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn cocpu_saradc2_wake_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_cocpu_saradc2_wake_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn cocpu_saradc1_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn cocpu_saradc2_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn cocpu_saradc1_error_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn cocpu_saradc2_error_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn cocpu_saradc1_wake_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn cocpu_saradc2_wake_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_cocpu_saradc1_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_cocpu_saradc2_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_cocpu_saradc1_error_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_cocpu_saradc2_error_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_cocpu_saradc1_wake_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_cocpu_saradc2_wake_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEnaW1ts(pub u32);

impl IntEnaW1ts {
    pub const fn set_cocpu_saradc1_int_ena_w1ts(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_cocpu_saradc2_int_ena_w1ts(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_cocpu_saradc1_error_int_ena_w1ts(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_cocpu_saradc2_error_int_ena_w1ts(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_cocpu_saradc1_wake_int_ena_w1ts(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_cocpu_saradc2_wake_int_ena_w1ts(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEnaW1tc(pub u32);

impl IntEnaW1tc {
    pub const fn set_cocpu_saradc1_int_ena_w1tc(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_cocpu_saradc2_int_ena_w1tc(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_cocpu_saradc1_error_int_ena_w1tc(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_cocpu_saradc2_error_int_ena_w1tc(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_cocpu_saradc1_wake_int_ena_w1tc(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_cocpu_saradc2_wake_int_ena_w1tc(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Wakeup(pub u32);

impl Wakeup {
    pub const fn sar_wakeup_th_low(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_sar_wakeup_th_low(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn sar_wakeup_th_high(self) -> u32 { get(self.0, 14, 12) }
    pub const fn set_sar_wakeup_th_high(&mut self, value: u32) { set(&mut self.0, 14, 12, value) }
    pub const fn sar_wakeup_over_upper_th(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn sar_wakeup_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_sar_wakeup_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn sar_wakeup_mode(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_sar_wakeup_mode(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WakeupSel(pub u32);

impl WakeupSel {
    pub const fn sar_wakeup_sel(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_sar_wakeup_sel(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SarHwWakeup(pub u32);

impl SarHwWakeup {
    pub const fn adc_hw_read_en_i(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_adc_hw_read_en_i(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn adc_hw_read_rate_i(self) -> u32 { get(self.0, 1, 16) }
    pub const fn set_adc_hw_read_rate_i(&mut self, value: u32) { set(&mut self.0, 1, 16, value) }
}

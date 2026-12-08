/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/lp_analog_peri_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct LpAnalogPeri {
    address: usize,
}

impl LpAnalogPeri {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn bod_mode0_cntl(self) -> Reg<BodMode0Cntl, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn bod_mode1_cntl(self) -> Reg<BodMode1Cntl, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn vdd_source_cntl(self) -> Reg<VddSourceCntl, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn vddbat_bod_cntl(self) -> Reg<VddbatBodCntl, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn vddbat_charge_cntl(self) -> Reg<VddbatChargeCntl, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn pg_glitch_cntl(self) -> Reg<PgGlitchCntl, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn fib_enable(self) -> Reg<FibEnable, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn lp_int_raw(self) -> Reg<LpIntRaw, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn lp_int_st(self) -> Reg<LpIntSt, R> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn lp_int_ena(self) -> Reg<LpIntEna, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn lp_int_clr(self) -> Reg<LpIntClr, W> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn touch_approach_work_meas_num(self) -> Reg<TouchApproachWorkMeasNum, RW> { unsafe { Reg::new(self.address + 0xfc) } }
    pub const fn touch_scan_ctrl1(self) -> Reg<TouchScanCtrl1, RW> { unsafe { Reg::new(self.address + 0x100) } }
    pub const fn touch_scan_ctrl2(self) -> Reg<TouchScanCtrl2, RW> { unsafe { Reg::new(self.address + 0x104) } }
    pub const fn touch_work(self) -> Reg<TouchWork, RW> { unsafe { Reg::new(self.address + 0x108) } }
    pub const fn touch_work_meas_num(self) -> Reg<TouchWorkMeasNum, RW> { unsafe { Reg::new(self.address + 0x10c) } }
    pub const fn touch_filter1(self) -> Reg<TouchFilter1, RW> { unsafe { Reg::new(self.address + 0x110) } }
    pub const fn touch_filter2(self) -> Reg<TouchFilter2, RW> { unsafe { Reg::new(self.address + 0x114) } }
    pub const fn touch_filter3(self) -> Reg<TouchFilter3, RW> { unsafe { Reg::new(self.address + 0x118) } }
    pub const fn touch_slp0(self) -> Reg<TouchSlp0, RW> { unsafe { Reg::new(self.address + 0x11c) } }
    pub const fn touch_slp1(self) -> Reg<TouchSlp1, RW> { unsafe { Reg::new(self.address + 0x120) } }
    pub const fn touch_clr(self) -> Reg<TouchClr, W> { unsafe { Reg::new(self.address + 0x124) } }
    pub const fn touch_approach(self) -> Reg<TouchApproach, RW> { unsafe { Reg::new(self.address + 0x128) } }
    pub const fn touch_freq_scan_para(self, n: usize) -> Reg<TouchFreqScanPara, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x12c + n * 0x4) } }
    pub const fn touch_ana_para(self) -> Reg<TouchAnaPara, RW> { unsafe { Reg::new(self.address + 0x138) } }
    pub const fn touch_mux0(self) -> Reg<TouchMux0, RW> { unsafe { Reg::new(self.address + 0x13c) } }
    pub const fn touch_mux1(self) -> Reg<TouchMux1, RW> { unsafe { Reg::new(self.address + 0x140) } }
    pub const fn touch_pad_th0(self, n: usize) -> Reg<TouchPadTh0, RW> { assert!(n < 15); unsafe { Reg::new(self.address + 0x144 + n * 0xc) } }
    pub const fn touch_pad_th1(self, n: usize) -> Reg<TouchPadTh1, RW> { assert!(n < 15); unsafe { Reg::new(self.address + 0x148 + n * 0xc) } }
    pub const fn touch_pad_th2(self, n: usize) -> Reg<TouchPadTh2, RW> { assert!(n < 15); unsafe { Reg::new(self.address + 0x14c + n * 0xc) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BodMode0Cntl(pub u32);

impl BodMode0Cntl {
    pub const fn bod_mode0_close_flash_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_bod_mode0_close_flash_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn bod_mode0_pd_rf_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_bod_mode0_pd_rf_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn bod_mode0_intr_wait(self) -> u32 { get(self.0, 8, 10) }
    pub const fn set_bod_mode0_intr_wait(&mut self, value: u32) { set(&mut self.0, 8, 10, value) }
    pub const fn bod_mode0_reset_wait(self) -> u32 { get(self.0, 18, 10) }
    pub const fn set_bod_mode0_reset_wait(&mut self, value: u32) { set(&mut self.0, 18, 10, value) }
    pub const fn bod_mode0_cnt_clr(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_bod_mode0_cnt_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn bod_mode0_intr_ena(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_bod_mode0_intr_ena(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn bod_mode0_reset_sel(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_bod_mode0_reset_sel(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn bod_mode0_reset_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_bod_mode0_reset_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BodMode1Cntl(pub u32);

impl BodMode1Cntl {
    pub const fn bod_mode1_reset_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_bod_mode1_reset_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VddSourceCntl(pub u32);

impl VddSourceCntl {
    pub const fn detmode_sel(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_detmode_sel(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn vgood_event_record(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_vbat_event_record_clr(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn bod_source_ena(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_bod_source_ena(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VddbatBodCntl(pub u32);

impl VddbatBodCntl {
    pub const fn vddbat_undervoltage_flag(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn vddbat_charger(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_vddbat_charger(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn vddbat_cnt_clr(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_vddbat_cnt_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn vddbat_upvoltage_target(self) -> u32 { get(self.0, 12, 10) }
    pub const fn set_vddbat_upvoltage_target(&mut self, value: u32) { set(&mut self.0, 12, 10, value) }
    pub const fn vddbat_undervoltage_target(self) -> u32 { get(self.0, 22, 10) }
    pub const fn set_vddbat_undervoltage_target(&mut self, value: u32) { set(&mut self.0, 22, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VddbatChargeCntl(pub u32);

impl VddbatChargeCntl {
    pub const fn vddbat_charge_undervoltage_flag(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn vddbat_charge_charger(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_vddbat_charge_charger(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn vddbat_charge_cnt_clr(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_vddbat_charge_cnt_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn vddbat_charge_upvoltage_target(self) -> u32 { get(self.0, 12, 10) }
    pub const fn set_vddbat_charge_upvoltage_target(&mut self, value: u32) { set(&mut self.0, 12, 10, value) }
    pub const fn vddbat_charge_undervoltage_target(self) -> u32 { get(self.0, 22, 10) }
    pub const fn set_vddbat_charge_undervoltage_target(&mut self, value: u32) { set(&mut self.0, 22, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PgGlitchCntl(pub u32);

impl PgGlitchCntl {
    pub const fn power_glitch_reset_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_power_glitch_reset_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FibEnable(pub u32);

impl FibEnable {
    pub const fn ana_fib_ena(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ana_fib_ena(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn vddbat_charge_upvoltage_int_raw(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_vddbat_charge_upvoltage_int_raw(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn vddbat_charge_undervoltage_int_raw(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_vddbat_charge_undervoltage_int_raw(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn vddbat_upvoltage_int_raw(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_vddbat_upvoltage_int_raw(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn vddbat_undervoltage_int_raw(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_vddbat_undervoltage_int_raw(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn bod_mode0_int_raw(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_bod_mode0_int_raw(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn vddbat_charge_upvoltage_int_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn vddbat_charge_undervoltage_int_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn vddbat_upvoltage_int_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn vddbat_undervoltage_int_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn bod_mode0_int_st(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn vddbat_charge_upvoltage_int_ena(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_vddbat_charge_upvoltage_int_ena(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn vddbat_charge_undervoltage_int_ena(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_vddbat_charge_undervoltage_int_ena(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn vddbat_upvoltage_int_ena(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_vddbat_upvoltage_int_ena(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn vddbat_undervoltage_int_ena(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_vddbat_undervoltage_int_ena(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn bod_mode0_int_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_bod_mode0_int_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_vddbat_charge_upvoltage_int_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_vddbat_charge_undervoltage_int_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_vddbat_upvoltage_int_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_vddbat_undervoltage_int_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_bod_mode0_int_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntRaw(pub u32);

impl LpIntRaw {
    pub const fn bod_mode0_lp_int_raw(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_bod_mode0_lp_int_raw(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntSt(pub u32);

impl LpIntSt {
    pub const fn bod_mode0_lp_int_st(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntEna(pub u32);

impl LpIntEna {
    pub const fn bod_mode0_lp_int_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_bod_mode0_lp_int_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntClr(pub u32);

impl LpIntClr {
    pub const fn set_bod_mode0_lp_int_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TouchApproachWorkMeasNum(pub u32);

impl TouchApproachWorkMeasNum {
    pub const fn touch_approach_meas_num2(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_touch_approach_meas_num2(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
    pub const fn touch_approach_meas_num1(self) -> u32 { get(self.0, 10, 10) }
    pub const fn set_touch_approach_meas_num1(&mut self, value: u32) { set(&mut self.0, 10, 10, value) }
    pub const fn touch_approach_meas_num0(self) -> u32 { get(self.0, 20, 10) }
    pub const fn set_touch_approach_meas_num0(&mut self, value: u32) { set(&mut self.0, 20, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TouchScanCtrl1(pub u32);

impl TouchScanCtrl1 {
    pub const fn touch_shield_pad_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_touch_shield_pad_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn touch_inactive_connection(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_touch_inactive_connection(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn touch_scan_pad_map(self) -> u32 { get(self.0, 2, 15) }
    pub const fn set_touch_scan_pad_map(&mut self, value: u32) { set(&mut self.0, 2, 15, value) }
    pub const fn touch_xpd_wait(self) -> u32 { get(self.0, 17, 15) }
    pub const fn set_touch_xpd_wait(&mut self, value: u32) { set(&mut self.0, 17, 15, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TouchScanCtrl2(pub u32);

impl TouchScanCtrl2 {
    pub const fn touch_timeout_num(self) -> u32 { get(self.0, 6, 16) }
    pub const fn set_touch_timeout_num(&mut self, value: u32) { set(&mut self.0, 6, 16, value) }
    pub const fn touch_timeout_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_touch_timeout_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn touch_out_ring(self) -> u32 { get(self.0, 23, 4) }
    pub const fn set_touch_out_ring(&mut self, value: u32) { set(&mut self.0, 23, 4, value) }
    pub const fn freq_scan_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_freq_scan_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn freq_scan_cnt_limit(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_freq_scan_cnt_limit(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TouchWork(pub u32);

impl TouchWork {
    pub const fn div_num2(self) -> u32 { get(self.0, 16, 3) }
    pub const fn set_div_num2(&mut self, value: u32) { set(&mut self.0, 16, 3, value) }
    pub const fn div_num1(self) -> u32 { get(self.0, 19, 3) }
    pub const fn set_div_num1(&mut self, value: u32) { set(&mut self.0, 19, 3, value) }
    pub const fn div_num0(self) -> u32 { get(self.0, 22, 3) }
    pub const fn set_div_num0(&mut self, value: u32) { set(&mut self.0, 22, 3, value) }
    pub const fn touch_out_sel(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_touch_out_sel(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_touch_out_reset(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn touch_out_gate(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_touch_out_gate(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TouchWorkMeasNum(pub u32);

impl TouchWorkMeasNum {
    pub const fn touch_meas_num2(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_touch_meas_num2(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
    pub const fn touch_meas_num1(self) -> u32 { get(self.0, 10, 10) }
    pub const fn set_touch_meas_num1(&mut self, value: u32) { set(&mut self.0, 10, 10, value) }
    pub const fn touch_meas_num0(self) -> u32 { get(self.0, 20, 10) }
    pub const fn set_touch_meas_num0(&mut self, value: u32) { set(&mut self.0, 20, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TouchFilter1(pub u32);

impl TouchFilter1 {
    pub const fn touch_nn_disupdate_benchmark_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_touch_nn_disupdate_benchmark_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn touch_hysteresis(self) -> u32 { get(self.0, 1, 2) }
    pub const fn set_touch_hysteresis(&mut self, value: u32) { set(&mut self.0, 1, 2, value) }
    pub const fn touch_nn_thres(self) -> u32 { get(self.0, 3, 2) }
    pub const fn set_touch_nn_thres(&mut self, value: u32) { set(&mut self.0, 3, 2, value) }
    pub const fn touch_noise_thres(self) -> u32 { get(self.0, 5, 2) }
    pub const fn set_touch_noise_thres(&mut self, value: u32) { set(&mut self.0, 5, 2, value) }
    pub const fn touch_smooth_lvl(self) -> u32 { get(self.0, 7, 2) }
    pub const fn set_touch_smooth_lvl(&mut self, value: u32) { set(&mut self.0, 7, 2, value) }
    pub const fn touch_jitter_step(self) -> u32 { get(self.0, 9, 4) }
    pub const fn set_touch_jitter_step(&mut self, value: u32) { set(&mut self.0, 9, 4, value) }
    pub const fn touch_filter_mode(self) -> u32 { get(self.0, 13, 3) }
    pub const fn set_touch_filter_mode(&mut self, value: u32) { set(&mut self.0, 13, 3, value) }
    pub const fn touch_filter_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_touch_filter_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn touch_nn_limit(self) -> u32 { get(self.0, 17, 4) }
    pub const fn set_touch_nn_limit(&mut self, value: u32) { set(&mut self.0, 17, 4, value) }
    pub const fn touch_approach_limit(self) -> u32 { get(self.0, 21, 8) }
    pub const fn set_touch_approach_limit(&mut self, value: u32) { set(&mut self.0, 21, 8, value) }
    pub const fn touch_debounce_limit(self) -> u32 { get(self.0, 29, 3) }
    pub const fn set_touch_debounce_limit(&mut self, value: u32) { set(&mut self.0, 29, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TouchFilter2(pub u32);

impl TouchFilter2 {
    pub const fn touch_outen(self) -> u32 { get(self.0, 15, 15) }
    pub const fn set_touch_outen(&mut self, value: u32) { set(&mut self.0, 15, 15, value) }
    pub const fn touch_bypass_noise_thres(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_touch_bypass_noise_thres(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn touch_bypass_nn_thres(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_touch_bypass_nn_thres(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TouchFilter3(pub u32);

impl TouchFilter3 {
    pub const fn touch_benchmark_sw(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_touch_benchmark_sw(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn set_touch_update_benchmark_sw(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TouchSlp0(pub u32);

impl TouchSlp0 {
    pub const fn touch_slp_th0(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_touch_slp_th0(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn set_touch_slp_channel_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn touch_slp_pad(self) -> u32 { get(self.0, 17, 4) }
    pub const fn set_touch_slp_pad(&mut self, value: u32) { set(&mut self.0, 17, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TouchSlp1(pub u32);

impl TouchSlp1 {
    pub const fn touch_slp_th2(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_touch_slp_th2(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn touch_slp_th1(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_touch_slp_th1(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TouchClr(pub u32);

impl TouchClr {
    pub const fn set_touch_channel_clr(&mut self, value: u32) { set(&mut self.0, 0, 15, value) }
    pub const fn set_touch_status_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TouchApproach(pub u32);

impl TouchApproach {
    pub const fn touch_approach_pad0(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_touch_approach_pad0(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn touch_approach_pad1(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_touch_approach_pad1(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn touch_approach_pad2(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_touch_approach_pad2(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn touch_slp_approach_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_touch_slp_approach_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TouchFreqScanPara(pub u32);

impl TouchFreqScanPara {
    pub const fn touch_freq_dcap_lpf(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_touch_freq_dcap_lpf(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn touch_freq_dres_lpf(self) -> u32 { get(self.0, 7, 2) }
    pub const fn set_touch_freq_dres_lpf(&mut self, value: u32) { set(&mut self.0, 7, 2, value) }
    pub const fn touch_freq_drv_ls(self) -> u32 { get(self.0, 9, 4) }
    pub const fn set_touch_freq_drv_ls(&mut self, value: u32) { set(&mut self.0, 9, 4, value) }
    pub const fn touch_freq_drv_hs(self) -> u32 { get(self.0, 13, 5) }
    pub const fn set_touch_freq_drv_hs(&mut self, value: u32) { set(&mut self.0, 13, 5, value) }
    pub const fn touch_freq_dbias(self) -> u32 { get(self.0, 18, 5) }
    pub const fn set_touch_freq_dbias(&mut self, value: u32) { set(&mut self.0, 18, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TouchAnaPara(pub u32);

impl TouchAnaPara {
    pub const fn touch_touch_buf_drv(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_touch_touch_buf_drv(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn touch_touch_en_cal(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_touch_touch_en_cal(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn touch_touch_dcap_cal(self) -> u32 { get(self.0, 4, 7) }
    pub const fn set_touch_touch_dcap_cal(&mut self, value: u32) { set(&mut self.0, 4, 7, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TouchMux0(pub u32);

impl TouchMux0 {
    pub const fn touch_data_sel(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_touch_data_sel(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn touch_freq_sel(self) -> u32 { get(self.0, 10, 2) }
    pub const fn set_touch_freq_sel(&mut self, value: u32) { set(&mut self.0, 10, 2, value) }
    pub const fn touch_bufsel(self) -> u32 { get(self.0, 12, 15) }
    pub const fn set_touch_bufsel(&mut self, value: u32) { set(&mut self.0, 12, 15, value) }
    pub const fn touch_done_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_touch_done_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn touch_done_force(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_touch_done_force(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn touch_fsm_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_touch_fsm_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn touch_start_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_touch_start_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn touch_start_force(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_touch_start_force(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TouchMux1(pub u32);

impl TouchMux1 {
    pub const fn touch_start(self) -> u32 { get(self.0, 0, 15) }
    pub const fn set_touch_start(&mut self, value: u32) { set(&mut self.0, 0, 15, value) }
    pub const fn touch_xpd(self) -> u32 { get(self.0, 15, 15) }
    pub const fn set_touch_xpd(&mut self, value: u32) { set(&mut self.0, 15, 15, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TouchPadTh0(pub u32);

impl TouchPadTh0 {
    pub const fn touch_pad_th0(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_touch_pad_th0(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TouchPadTh1(pub u32);

impl TouchPadTh1 {
    pub const fn touch_pad_th1(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_touch_pad_th1(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TouchPadTh2(pub u32);

impl TouchPadTh2 {
    pub const fn touch_pad_th2(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_touch_pad_th2(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn lp_analog_peri_date(self) -> u32 { get(self.0, 0, 31) }
    pub const fn set_lp_analog_peri_date(&mut self, value: u32) { set(&mut self.0, 0, 31, value) }
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

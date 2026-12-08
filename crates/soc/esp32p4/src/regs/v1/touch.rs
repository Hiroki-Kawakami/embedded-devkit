/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/touch_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Touch {
    address: usize,
}

impl Touch {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn chn_status(self) -> Reg<ChnStatus, R> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn status_0(self) -> Reg<Status0, R> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn status_1(self) -> Reg<Status1, R> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn status_2(self) -> Reg<Status2, R> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn status_3(self) -> Reg<Status3, R> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn status_4(self) -> Reg<Status4, R> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn status_5(self) -> Reg<Status5, R> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn status_6(self) -> Reg<Status6, R> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn status_7(self) -> Reg<Status7, R> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn status_8(self) -> Reg<Status8, R> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn status_9(self) -> Reg<Status9, R> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn status_10(self) -> Reg<Status10, R> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn status_11(self) -> Reg<Status11, R> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn status_12(self) -> Reg<Status12, R> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn status_13(self) -> Reg<Status13, R> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn status_14(self) -> Reg<Status14, R> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn status_15(self) -> Reg<Status15, R> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn status_16(self) -> Reg<Status16, R> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn status_17(self) -> Reg<Status17, R> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn chn_tmp_status(self) -> Reg<ChnTmpStatus, R> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x100) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn scan_done_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_scan_done_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn done_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_done_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn active_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_active_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn inactive_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_inactive_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn timeout_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_timeout_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn approach_loop_done_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_approach_loop_done_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn scan_done_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn done_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn active_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn inactive_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn timeout_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn approach_loop_done_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn scan_done_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_scan_done_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn done_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_done_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn active_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_active_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn inactive_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_inactive_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn timeout_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_timeout_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn approach_loop_done_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_approach_loop_done_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_scan_done_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_done_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_active_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_inactive_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_timeout_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_approach_loop_done_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChnStatus(pub u32);

impl ChnStatus {
    pub const fn pad_active(self) -> u32 { get(self.0, 0, 15) }
    pub const fn meas_done(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn scan_curr(self) -> u32 { get(self.0, 16, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status0(pub u32);

impl Status0 {
    pub const fn pad0_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn pad0_debounce_cnt(self) -> u32 { get(self.0, 16, 3) }
    pub const fn pad0_neg_noise_cnt(self) -> u32 { get(self.0, 19, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status1(pub u32);

impl Status1 {
    pub const fn pad1_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn pad1_debounce_cnt(self) -> u32 { get(self.0, 16, 3) }
    pub const fn pad1_neg_noise_cnt(self) -> u32 { get(self.0, 19, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status2(pub u32);

impl Status2 {
    pub const fn pad2_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn pad2_debounce_cnt(self) -> u32 { get(self.0, 16, 3) }
    pub const fn pad2_neg_noise_cnt(self) -> u32 { get(self.0, 19, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status3(pub u32);

impl Status3 {
    pub const fn pad3_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn pad3_debounce_cnt(self) -> u32 { get(self.0, 16, 3) }
    pub const fn pad3_neg_noise_cnt(self) -> u32 { get(self.0, 19, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status4(pub u32);

impl Status4 {
    pub const fn pad4_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn pad4_debounce_cnt(self) -> u32 { get(self.0, 16, 3) }
    pub const fn pad4_neg_noise_cnt(self) -> u32 { get(self.0, 19, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status5(pub u32);

impl Status5 {
    pub const fn pad5_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn pad5_debounce_cnt(self) -> u32 { get(self.0, 16, 3) }
    pub const fn pad5_neg_noise_cnt(self) -> u32 { get(self.0, 19, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status6(pub u32);

impl Status6 {
    pub const fn pad6_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn pad6_debounce_cnt(self) -> u32 { get(self.0, 16, 3) }
    pub const fn pad6_neg_noise_cnt(self) -> u32 { get(self.0, 19, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status7(pub u32);

impl Status7 {
    pub const fn pad7_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn pad7_debounce_cnt(self) -> u32 { get(self.0, 16, 3) }
    pub const fn pad7_neg_noise_cnt(self) -> u32 { get(self.0, 19, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status8(pub u32);

impl Status8 {
    pub const fn pad8_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn pad8_debounce_cnt(self) -> u32 { get(self.0, 16, 3) }
    pub const fn pad8_neg_noise_cnt(self) -> u32 { get(self.0, 19, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status9(pub u32);

impl Status9 {
    pub const fn pad9_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn pad9_debounce_cnt(self) -> u32 { get(self.0, 16, 3) }
    pub const fn pad9_neg_noise_cnt(self) -> u32 { get(self.0, 19, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status10(pub u32);

impl Status10 {
    pub const fn pad10_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn pad10_debounce_cnt(self) -> u32 { get(self.0, 16, 3) }
    pub const fn pad10_neg_noise_cnt(self) -> u32 { get(self.0, 19, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status11(pub u32);

impl Status11 {
    pub const fn pad11_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn pad11_debounce_cnt(self) -> u32 { get(self.0, 16, 3) }
    pub const fn pad11_neg_noise_cnt(self) -> u32 { get(self.0, 19, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status12(pub u32);

impl Status12 {
    pub const fn pad12_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn pad12_debounce_cnt(self) -> u32 { get(self.0, 16, 3) }
    pub const fn pad12_neg_noise_cnt(self) -> u32 { get(self.0, 19, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status13(pub u32);

impl Status13 {
    pub const fn pad13_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn pad13_debounce_cnt(self) -> u32 { get(self.0, 16, 3) }
    pub const fn pad13_neg_noise_cnt(self) -> u32 { get(self.0, 19, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status14(pub u32);

impl Status14 {
    pub const fn pad14_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn pad14_debounce_cnt(self) -> u32 { get(self.0, 16, 3) }
    pub const fn pad14_neg_noise_cnt(self) -> u32 { get(self.0, 19, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status15(pub u32);

impl Status15 {
    pub const fn slp_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn slp_debounce_cnt(self) -> u32 { get(self.0, 16, 3) }
    pub const fn slp_neg_noise_cnt(self) -> u32 { get(self.0, 19, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status16(pub u32);

impl Status16 {
    pub const fn approach_pad2_cnt(self) -> u32 { get(self.0, 0, 8) }
    pub const fn approach_pad1_cnt(self) -> u32 { get(self.0, 8, 8) }
    pub const fn approach_pad0_cnt(self) -> u32 { get(self.0, 16, 8) }
    pub const fn slp_approach_cnt(self) -> u32 { get(self.0, 24, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status17(pub u32);

impl Status17 {
    pub const fn dcap_lpf(self) -> u32 { get(self.0, 0, 7) }
    pub const fn dres_lpf(self) -> u32 { get(self.0, 7, 2) }
    pub const fn drv_ls(self) -> u32 { get(self.0, 9, 4) }
    pub const fn drv_hs(self) -> u32 { get(self.0, 13, 5) }
    pub const fn dbias(self) -> u32 { get(self.0, 18, 5) }
    pub const fn freq_scan_cnt(self) -> u32 { get(self.0, 23, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChnTmpStatus(pub u32);

impl ChnTmpStatus {
    pub const fn pad_inactive_status(self) -> u32 { get(self.0, 0, 15) }
    pub const fn pad_active_status(self) -> u32 { get(self.0, 15, 15) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

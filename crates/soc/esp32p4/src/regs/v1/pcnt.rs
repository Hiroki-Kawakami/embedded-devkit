/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/pcnt_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Pcnt {
    address: usize,
}

impl Pcnt {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn u_conf0(self, n: usize) -> Reg<UConf0, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x0 + n * 0xc) } }
    pub const fn u_conf1(self, n: usize) -> Reg<UConf1, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x4 + n * 0xc) } }
    pub const fn u_conf2(self, n: usize) -> Reg<UConf2, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x8 + n * 0xc) } }
    pub const fn u_cnt(self, n: usize) -> Reg<UCnt, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x30 + n * 0x4) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn u_status(self, n: usize) -> Reg<UStatus, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x50 + n * 0x4) } }
    pub const fn ctrl(self) -> Reg<Ctrl, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn u3_change_conf(self) -> Reg<U3ChangeConf, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn u2_change_conf(self) -> Reg<U2ChangeConf, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn u1_change_conf(self) -> Reg<U1ChangeConf, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn u0_change_conf(self) -> Reg<U0ChangeConf, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0xfc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UConf0(pub u32);

impl UConf0 {
    pub const fn filter_thres_u(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_filter_thres_u(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
    pub const fn filter_en_u(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_filter_en_u(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn thr_zero_en_u(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_thr_zero_en_u(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn thr_h_lim_en_u(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_thr_h_lim_en_u(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn thr_l_lim_en_u(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_thr_l_lim_en_u(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn thr_thres0_en_u(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_thr_thres0_en_u(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn thr_thres1_en_u(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_thr_thres1_en_u(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn ch0_neg_mode_u(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_ch0_neg_mode_u(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn ch0_pos_mode_u(self) -> u32 { get(self.0, 18, 2) }
    pub const fn set_ch0_pos_mode_u(&mut self, value: u32) { set(&mut self.0, 18, 2, value) }
    pub const fn ch0_hctrl_mode_u(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_ch0_hctrl_mode_u(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn ch0_lctrl_mode_u(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_ch0_lctrl_mode_u(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
    pub const fn ch1_neg_mode_u(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_ch1_neg_mode_u(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
    pub const fn ch1_pos_mode_u(self) -> u32 { get(self.0, 26, 2) }
    pub const fn set_ch1_pos_mode_u(&mut self, value: u32) { set(&mut self.0, 26, 2, value) }
    pub const fn ch1_hctrl_mode_u(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_ch1_hctrl_mode_u(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
    pub const fn ch1_lctrl_mode_u(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_ch1_lctrl_mode_u(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UConf1(pub u32);

impl UConf1 {
    pub const fn cnt_thres0_u(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_cnt_thres0_u(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn cnt_thres1_u(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_cnt_thres1_u(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UConf2(pub u32);

impl UConf2 {
    pub const fn cnt_h_lim_u(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_cnt_h_lim_u(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn cnt_l_lim_u(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_cnt_l_lim_u(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UCnt(pub u32);

impl UCnt {
    pub const fn pulse_cnt_u(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn cnt_thr_event_u0_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cnt_thr_event_u0_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn cnt_thr_event_u1_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_cnt_thr_event_u1_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn cnt_thr_event_u2_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_cnt_thr_event_u2_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn cnt_thr_event_u3_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_cnt_thr_event_u3_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn cnt_thr_event_u0_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn cnt_thr_event_u1_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn cnt_thr_event_u2_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn cnt_thr_event_u3_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn cnt_thr_event_u0_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cnt_thr_event_u0_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn cnt_thr_event_u1_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_cnt_thr_event_u1_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn cnt_thr_event_u2_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_cnt_thr_event_u2_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn cnt_thr_event_u3_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_cnt_thr_event_u3_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_cnt_thr_event_u0_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_cnt_thr_event_u1_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_cnt_thr_event_u2_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_cnt_thr_event_u3_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UStatus(pub u32);

impl UStatus {
    pub const fn cnt_thr_zero_mode_u(self) -> u32 { get(self.0, 0, 2) }
    pub const fn cnt_thr_thres1_lat_u(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn cnt_thr_thres0_lat_u(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn cnt_thr_l_lim_lat_u(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn cnt_thr_h_lim_lat_u(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn cnt_thr_zero_lat_u(self) -> bool { get(self.0, 6, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctrl(pub u32);

impl Ctrl {
    pub const fn pulse_cnt_rst_u0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_pulse_cnt_rst_u0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn cnt_pause_u0(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_cnt_pause_u0(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn pulse_cnt_rst_u1(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_pulse_cnt_rst_u1(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn cnt_pause_u1(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_cnt_pause_u1(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn pulse_cnt_rst_u2(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_pulse_cnt_rst_u2(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn cnt_pause_u2(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_cnt_pause_u2(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn pulse_cnt_rst_u3(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_pulse_cnt_rst_u3(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn cnt_pause_u3(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_cnt_pause_u3(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn delta_change_en_u0(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_delta_change_en_u0(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn delta_change_en_u1(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_delta_change_en_u1(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn delta_change_en_u2(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_delta_change_en_u2(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn delta_change_en_u3(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_delta_change_en_u3(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn clk_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct U3ChangeConf(pub u32);

impl U3ChangeConf {
    pub const fn cnt_step_u3(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_cnt_step_u3(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn cnt_step_lim_u3(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_cnt_step_lim_u3(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct U2ChangeConf(pub u32);

impl U2ChangeConf {
    pub const fn cnt_step_u2(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_cnt_step_u2(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn cnt_step_lim_u2(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_cnt_step_lim_u2(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct U1ChangeConf(pub u32);

impl U1ChangeConf {
    pub const fn cnt_step_u1(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_cnt_step_u1(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn cnt_step_lim_u1(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_cnt_step_lim_u1(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct U0ChangeConf(pub u32);

impl U0ChangeConf {
    pub const fn cnt_step_u0(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_cnt_step_u0(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn cnt_step_lim_u0(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_cnt_step_lim_u0(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/ledc_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Ledc {
    address: usize,
}

impl Ledc {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn ch_conf0(self, n: usize) -> Reg<ChConf0, RW> { assert!(n < 8); unsafe { Reg::new(self.address + 0x0 + n * 0x14) } }
    pub const fn ch_hpoint(self, n: usize) -> Reg<ChHpoint, RW> { assert!(n < 8); unsafe { Reg::new(self.address + 0x4 + n * 0x14) } }
    pub const fn ch_duty(self, n: usize) -> Reg<ChDuty, RW> { assert!(n < 8); unsafe { Reg::new(self.address + 0x8 + n * 0x14) } }
    pub const fn ch_conf1(self, n: usize) -> Reg<ChConf1, RW> { assert!(n < 8); unsafe { Reg::new(self.address + 0xc + n * 0x14) } }
    pub const fn ch_duty_r(self, n: usize) -> Reg<ChDutyR, R> { assert!(n < 8); unsafe { Reg::new(self.address + 0x10 + n * 0x14) } }
    pub const fn timer_conf(self, n: usize) -> Reg<TimerConf, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0xa0 + n * 0x8) } }
    pub const fn timer_value(self, n: usize) -> Reg<TimerValue, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0xa4 + n * 0x8) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0xc0) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0xc4) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0xc8) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0xcc) } }
    pub const fn ch_gamma_conf(self, n: usize) -> Reg<ChGammaConf, RW> { assert!(n < 8); unsafe { Reg::new(self.address + 0x100 + n * 0x4) } }
    pub const fn evt_task_en0(self) -> Reg<EvtTaskEn0, RW> { unsafe { Reg::new(self.address + 0x120) } }
    pub const fn evt_task_en1(self) -> Reg<EvtTaskEn1, RW> { unsafe { Reg::new(self.address + 0x124) } }
    pub const fn evt_task_en2(self) -> Reg<EvtTaskEn2, RW> { unsafe { Reg::new(self.address + 0x128) } }
    pub const fn timer_cmp(self, n: usize) -> Reg<TimerCmp, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x140 + n * 0x4) } }
    pub const fn timer_cnt_cap(self, n: usize) -> Reg<TimerCntCap, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x150 + n * 0x4) } }
    pub const fn conf(self) -> Reg<Conf, RW> { unsafe { Reg::new(self.address + 0x170) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x174) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChConf0(pub u32);

impl ChConf0 {
    pub const fn timer_sel_ch(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_timer_sel_ch(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn sig_out_en_ch(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_sig_out_en_ch(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn idle_lv_ch(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_idle_lv_ch(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_para_up_ch(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ovf_num_ch(self) -> u32 { get(self.0, 5, 10) }
    pub const fn set_ovf_num_ch(&mut self, value: u32) { set(&mut self.0, 5, 10, value) }
    pub const fn ovf_cnt_en_ch(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_ovf_cnt_en_ch(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_ovf_cnt_reset_ch(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChHpoint(pub u32);

impl ChHpoint {
    pub const fn hpoint_ch(self) -> u32 { get(self.0, 0, 20) }
    pub const fn set_hpoint_ch(&mut self, value: u32) { set(&mut self.0, 0, 20, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChDuty(pub u32);

impl ChDuty {
    pub const fn duty_ch(self) -> u32 { get(self.0, 0, 25) }
    pub const fn set_duty_ch(&mut self, value: u32) { set(&mut self.0, 0, 25, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChConf1(pub u32);

impl ChConf1 {
    pub const fn duty_start_ch(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_duty_start_ch(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChDutyR(pub u32);

impl ChDutyR {
    pub const fn duty_ch_r(self) -> u32 { get(self.0, 0, 25) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimerConf(pub u32);

impl TimerConf {
    pub const fn timer_duty_res(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_timer_duty_res(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn clk_div_timer(self) -> u32 { get(self.0, 5, 18) }
    pub const fn set_clk_div_timer(&mut self, value: u32) { set(&mut self.0, 5, 18, value) }
    pub const fn timer_pause(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_timer_pause(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn timer_rst(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_timer_rst(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn tick_sel_timer(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_tick_sel_timer(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_timer_para_up(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimerValue(pub u32);

impl TimerValue {
    pub const fn timer_cnt(self) -> u32 { get(self.0, 0, 20) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn timer0_ovf_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_timer0_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn timer1_ovf_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_timer1_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn timer2_ovf_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_timer2_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn timer3_ovf_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_timer3_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn duty_chng_end_ch0_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_duty_chng_end_ch0_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn duty_chng_end_ch1_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_duty_chng_end_ch1_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn duty_chng_end_ch2_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_duty_chng_end_ch2_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn duty_chng_end_ch3_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_duty_chng_end_ch3_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn duty_chng_end_ch4_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_duty_chng_end_ch4_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn duty_chng_end_ch5_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_duty_chng_end_ch5_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn duty_chng_end_ch6_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_duty_chng_end_ch6_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn duty_chng_end_ch7_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_duty_chng_end_ch7_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ovf_cnt_ch0_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_ovf_cnt_ch0_int_raw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn ovf_cnt_ch1_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ovf_cnt_ch1_int_raw(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ovf_cnt_ch2_int_raw(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ovf_cnt_ch2_int_raw(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ovf_cnt_ch3_int_raw(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_ovf_cnt_ch3_int_raw(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn ovf_cnt_ch4_int_raw(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ovf_cnt_ch4_int_raw(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ovf_cnt_ch5_int_raw(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_ovf_cnt_ch5_int_raw(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn ovf_cnt_ch6_int_raw(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_ovf_cnt_ch6_int_raw(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn ovf_cnt_ch7_int_raw(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_ovf_cnt_ch7_int_raw(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn timer0_ovf_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn timer1_ovf_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn timer2_ovf_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn timer3_ovf_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn duty_chng_end_ch0_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn duty_chng_end_ch1_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn duty_chng_end_ch2_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn duty_chng_end_ch3_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn duty_chng_end_ch4_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn duty_chng_end_ch5_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn duty_chng_end_ch6_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn duty_chng_end_ch7_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn ovf_cnt_ch0_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn ovf_cnt_ch1_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn ovf_cnt_ch2_int_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn ovf_cnt_ch3_int_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn ovf_cnt_ch4_int_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn ovf_cnt_ch5_int_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn ovf_cnt_ch6_int_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn ovf_cnt_ch7_int_st(self) -> bool { get(self.0, 19, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn timer0_ovf_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_timer0_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn timer1_ovf_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_timer1_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn timer2_ovf_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_timer2_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn timer3_ovf_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_timer3_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn duty_chng_end_ch0_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_duty_chng_end_ch0_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn duty_chng_end_ch1_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_duty_chng_end_ch1_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn duty_chng_end_ch2_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_duty_chng_end_ch2_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn duty_chng_end_ch3_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_duty_chng_end_ch3_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn duty_chng_end_ch4_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_duty_chng_end_ch4_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn duty_chng_end_ch5_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_duty_chng_end_ch5_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn duty_chng_end_ch6_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_duty_chng_end_ch6_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn duty_chng_end_ch7_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_duty_chng_end_ch7_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ovf_cnt_ch0_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_ovf_cnt_ch0_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn ovf_cnt_ch1_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ovf_cnt_ch1_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ovf_cnt_ch2_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ovf_cnt_ch2_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ovf_cnt_ch3_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_ovf_cnt_ch3_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn ovf_cnt_ch4_int_ena(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ovf_cnt_ch4_int_ena(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ovf_cnt_ch5_int_ena(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_ovf_cnt_ch5_int_ena(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn ovf_cnt_ch6_int_ena(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_ovf_cnt_ch6_int_ena(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn ovf_cnt_ch7_int_ena(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_ovf_cnt_ch7_int_ena(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_timer0_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_timer1_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_timer2_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_timer3_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_duty_chng_end_ch0_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_duty_chng_end_ch1_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_duty_chng_end_ch2_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_duty_chng_end_ch3_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_duty_chng_end_ch4_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_duty_chng_end_ch5_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_duty_chng_end_ch6_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_duty_chng_end_ch7_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_ovf_cnt_ch0_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_ovf_cnt_ch1_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_ovf_cnt_ch2_int_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_ovf_cnt_ch3_int_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_ovf_cnt_ch4_int_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_ovf_cnt_ch5_int_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_ovf_cnt_ch6_int_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_ovf_cnt_ch7_int_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChGammaConf(pub u32);

impl ChGammaConf {
    pub const fn ch_gamma_entry_num(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_ch_gamma_entry_num(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn set_ch_gamma_pause(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_ch_gamma_resume(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EvtTaskEn0(pub u32);

impl EvtTaskEn0 {
    pub const fn evt_duty_chng_end_ch0_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_evt_duty_chng_end_ch0_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn evt_duty_chng_end_ch1_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_evt_duty_chng_end_ch1_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn evt_duty_chng_end_ch2_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_evt_duty_chng_end_ch2_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn evt_duty_chng_end_ch3_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_evt_duty_chng_end_ch3_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn evt_duty_chng_end_ch4_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_evt_duty_chng_end_ch4_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn evt_duty_chng_end_ch5_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_evt_duty_chng_end_ch5_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn evt_duty_chng_end_ch6_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_evt_duty_chng_end_ch6_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn evt_duty_chng_end_ch7_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_evt_duty_chng_end_ch7_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn evt_ovf_cnt_pls_ch0_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_evt_ovf_cnt_pls_ch0_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn evt_ovf_cnt_pls_ch1_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_evt_ovf_cnt_pls_ch1_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn evt_ovf_cnt_pls_ch2_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_evt_ovf_cnt_pls_ch2_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn evt_ovf_cnt_pls_ch3_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_evt_ovf_cnt_pls_ch3_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn evt_ovf_cnt_pls_ch4_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_evt_ovf_cnt_pls_ch4_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn evt_ovf_cnt_pls_ch5_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_evt_ovf_cnt_pls_ch5_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn evt_ovf_cnt_pls_ch6_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_evt_ovf_cnt_pls_ch6_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn evt_ovf_cnt_pls_ch7_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_evt_ovf_cnt_pls_ch7_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn evt_time_ovf_timer0_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_evt_time_ovf_timer0_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn evt_time_ovf_timer1_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_evt_time_ovf_timer1_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn evt_time_ovf_timer2_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_evt_time_ovf_timer2_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn evt_time_ovf_timer3_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_evt_time_ovf_timer3_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn evt_timer0_cmp_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_evt_timer0_cmp_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn evt_timer1_cmp_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_evt_timer1_cmp_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn evt_timer2_cmp_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_evt_timer2_cmp_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn evt_timer3_cmp_en(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_evt_timer3_cmp_en(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn task_duty_scale_update_ch0_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_task_duty_scale_update_ch0_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn task_duty_scale_update_ch1_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_task_duty_scale_update_ch1_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn task_duty_scale_update_ch2_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_task_duty_scale_update_ch2_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn task_duty_scale_update_ch3_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_task_duty_scale_update_ch3_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn task_duty_scale_update_ch4_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_task_duty_scale_update_ch4_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn task_duty_scale_update_ch5_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_task_duty_scale_update_ch5_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn task_duty_scale_update_ch6_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_task_duty_scale_update_ch6_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn task_duty_scale_update_ch7_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_task_duty_scale_update_ch7_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EvtTaskEn1(pub u32);

impl EvtTaskEn1 {
    pub const fn task_timer0_res_update_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_task_timer0_res_update_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn task_timer1_res_update_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_task_timer1_res_update_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn task_timer2_res_update_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_task_timer2_res_update_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn task_timer3_res_update_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_task_timer3_res_update_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn task_timer0_cap_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_task_timer0_cap_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn task_timer1_cap_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_task_timer1_cap_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn task_timer2_cap_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_task_timer2_cap_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn task_timer3_cap_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_task_timer3_cap_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn task_sig_out_dis_ch0_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_task_sig_out_dis_ch0_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn task_sig_out_dis_ch1_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_task_sig_out_dis_ch1_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn task_sig_out_dis_ch2_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_task_sig_out_dis_ch2_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn task_sig_out_dis_ch3_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_task_sig_out_dis_ch3_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn task_sig_out_dis_ch4_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_task_sig_out_dis_ch4_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn task_sig_out_dis_ch5_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_task_sig_out_dis_ch5_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn task_sig_out_dis_ch6_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_task_sig_out_dis_ch6_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn task_sig_out_dis_ch7_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_task_sig_out_dis_ch7_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn task_ovf_cnt_rst_ch0_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_task_ovf_cnt_rst_ch0_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn task_ovf_cnt_rst_ch1_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_task_ovf_cnt_rst_ch1_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn task_ovf_cnt_rst_ch2_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_task_ovf_cnt_rst_ch2_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn task_ovf_cnt_rst_ch3_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_task_ovf_cnt_rst_ch3_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn task_ovf_cnt_rst_ch4_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_task_ovf_cnt_rst_ch4_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn task_ovf_cnt_rst_ch5_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_task_ovf_cnt_rst_ch5_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn task_ovf_cnt_rst_ch6_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_task_ovf_cnt_rst_ch6_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn task_ovf_cnt_rst_ch7_en(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_task_ovf_cnt_rst_ch7_en(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn task_timer0_rst_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_task_timer0_rst_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn task_timer1_rst_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_task_timer1_rst_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn task_timer2_rst_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_task_timer2_rst_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn task_timer3_rst_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_task_timer3_rst_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn task_timer0_pause_resume_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_task_timer0_pause_resume_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn task_timer1_pause_resume_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_task_timer1_pause_resume_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn task_timer2_pause_resume_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_task_timer2_pause_resume_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn task_timer3_pause_resume_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_task_timer3_pause_resume_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EvtTaskEn2(pub u32);

impl EvtTaskEn2 {
    pub const fn task_gamma_restart_ch0_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_task_gamma_restart_ch0_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn task_gamma_restart_ch1_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_task_gamma_restart_ch1_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn task_gamma_restart_ch2_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_task_gamma_restart_ch2_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn task_gamma_restart_ch3_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_task_gamma_restart_ch3_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn task_gamma_restart_ch4_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_task_gamma_restart_ch4_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn task_gamma_restart_ch5_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_task_gamma_restart_ch5_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn task_gamma_restart_ch6_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_task_gamma_restart_ch6_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn task_gamma_restart_ch7_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_task_gamma_restart_ch7_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn task_gamma_pause_ch0_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_task_gamma_pause_ch0_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn task_gamma_pause_ch1_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_task_gamma_pause_ch1_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn task_gamma_pause_ch2_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_task_gamma_pause_ch2_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn task_gamma_pause_ch3_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_task_gamma_pause_ch3_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn task_gamma_pause_ch4_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_task_gamma_pause_ch4_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn task_gamma_pause_ch5_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_task_gamma_pause_ch5_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn task_gamma_pause_ch6_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_task_gamma_pause_ch6_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn task_gamma_pause_ch7_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_task_gamma_pause_ch7_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn task_gamma_resume_ch0_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_task_gamma_resume_ch0_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn task_gamma_resume_ch1_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_task_gamma_resume_ch1_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn task_gamma_resume_ch2_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_task_gamma_resume_ch2_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn task_gamma_resume_ch3_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_task_gamma_resume_ch3_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn task_gamma_resume_ch4_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_task_gamma_resume_ch4_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn task_gamma_resume_ch5_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_task_gamma_resume_ch5_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn task_gamma_resume_ch6_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_task_gamma_resume_ch6_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn task_gamma_resume_ch7_en(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_task_gamma_resume_ch7_en(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimerCmp(pub u32);

impl TimerCmp {
    pub const fn timer_cmp(self) -> u32 { get(self.0, 0, 20) }
    pub const fn set_timer_cmp(&mut self, value: u32) { set(&mut self.0, 0, 20, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimerCntCap(pub u32);

impl TimerCntCap {
    pub const fn timer_cnt_cap(self) -> u32 { get(self.0, 0, 20) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Conf(pub u32);

impl Conf {
    pub const fn apb_clk_sel(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_apb_clk_sel(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn gamma_ram_clk_en_ch0(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gamma_ram_clk_en_ch0(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gamma_ram_clk_en_ch1(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gamma_ram_clk_en_ch1(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gamma_ram_clk_en_ch2(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gamma_ram_clk_en_ch2(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gamma_ram_clk_en_ch3(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gamma_ram_clk_en_ch3(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gamma_ram_clk_en_ch4(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gamma_ram_clk_en_ch4(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gamma_ram_clk_en_ch5(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gamma_ram_clk_en_ch5(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gamma_ram_clk_en_ch6(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gamma_ram_clk_en_ch6(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gamma_ram_clk_en_ch7(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gamma_ram_clk_en_ch7(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn ledc_date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_ledc_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/timer_group_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct TimerGroup {
    address: usize,
}

impl TimerGroup {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn t0config(self) -> Reg<T0config, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn t0lo(self) -> Reg<T0lo, R> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn t0hi(self) -> Reg<T0hi, R> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn t0update(self) -> Reg<T0update, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn t0alarmlo(self) -> Reg<T0alarmlo, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn t0alarmhi(self) -> Reg<T0alarmhi, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn t0loadlo(self) -> Reg<T0loadlo, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn t0loadhi(self) -> Reg<T0loadhi, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn t0load(self) -> Reg<T0load, W> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn wdtconfig0(self) -> Reg<Wdtconfig0, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn wdtconfig1(self) -> Reg<Wdtconfig1, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn wdtconfig2(self) -> Reg<Wdtconfig2, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn wdtconfig3(self) -> Reg<Wdtconfig3, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn wdtconfig4(self) -> Reg<Wdtconfig4, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn wdtconfig5(self) -> Reg<Wdtconfig5, RW> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn wdtfeed(self) -> Reg<Wdtfeed, W> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn wdtwprotect(self) -> Reg<Wdtwprotect, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn rtccalicfg(self) -> Reg<Rtccalicfg, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn rtccalicfg1(self) -> Reg<Rtccalicfg1, R> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn int_ena_timers(self) -> Reg<IntEnaTimers, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn int_raw_timers(self) -> Reg<IntRawTimers, RW> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn int_st_timers(self) -> Reg<IntStTimers, R> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn int_clr_timers(self) -> Reg<IntClrTimers, W> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn rtccalicfg2(self) -> Reg<Rtccalicfg2, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn ntimers_date(self) -> Reg<NtimersDate, RW> { unsafe { Reg::new(self.address + 0xf8) } }
    pub const fn regclk(self) -> Reg<Regclk, RW> { unsafe { Reg::new(self.address + 0xfc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct T0config(pub u32);

impl T0config {
    pub const fn t0_use_xtal(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_t0_use_xtal(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn t0_alarm_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_t0_alarm_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_t0_divcnt_rst(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn t0_divider(self) -> u32 { get(self.0, 13, 16) }
    pub const fn set_t0_divider(&mut self, value: u32) { set(&mut self.0, 13, 16, value) }
    pub const fn t0_autoreload(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_t0_autoreload(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn t0_increase(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_t0_increase(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn t0_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_t0_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct T0lo(pub u32);

impl T0lo {
    pub const fn t0_lo(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct T0hi(pub u32);

impl T0hi {
    pub const fn t0_hi(self) -> u32 { get(self.0, 0, 22) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct T0update(pub u32);

impl T0update {
    pub const fn t0_update(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_t0_update(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct T0alarmlo(pub u32);

impl T0alarmlo {
    pub const fn t0_alarm_lo(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_t0_alarm_lo(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct T0alarmhi(pub u32);

impl T0alarmhi {
    pub const fn t0_alarm_hi(self) -> u32 { get(self.0, 0, 22) }
    pub const fn set_t0_alarm_hi(&mut self, value: u32) { set(&mut self.0, 0, 22, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct T0loadlo(pub u32);

impl T0loadlo {
    pub const fn t0_load_lo(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_t0_load_lo(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct T0loadhi(pub u32);

impl T0loadhi {
    pub const fn t0_load_hi(self) -> u32 { get(self.0, 0, 22) }
    pub const fn set_t0_load_hi(&mut self, value: u32) { set(&mut self.0, 0, 22, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct T0load(pub u32);

impl T0load {
    pub const fn set_t0_load(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Wdtconfig0(pub u32);

impl Wdtconfig0 {
    pub const fn wdt_appcpu_reset_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_wdt_appcpu_reset_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn wdt_procpu_reset_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_wdt_procpu_reset_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn wdt_flashboot_mod_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_wdt_flashboot_mod_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn wdt_sys_reset_length(self) -> u32 { get(self.0, 15, 3) }
    pub const fn set_wdt_sys_reset_length(&mut self, value: u32) { set(&mut self.0, 15, 3, value) }
    pub const fn wdt_cpu_reset_length(self) -> u32 { get(self.0, 18, 3) }
    pub const fn set_wdt_cpu_reset_length(&mut self, value: u32) { set(&mut self.0, 18, 3, value) }
    pub const fn wdt_use_xtal(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_wdt_use_xtal(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_wdt_conf_update_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn wdt_stg3(self) -> u32 { get(self.0, 23, 2) }
    pub const fn set_wdt_stg3(&mut self, value: u32) { set(&mut self.0, 23, 2, value) }
    pub const fn wdt_stg2(self) -> u32 { get(self.0, 25, 2) }
    pub const fn set_wdt_stg2(&mut self, value: u32) { set(&mut self.0, 25, 2, value) }
    pub const fn wdt_stg1(self) -> u32 { get(self.0, 27, 2) }
    pub const fn set_wdt_stg1(&mut self, value: u32) { set(&mut self.0, 27, 2, value) }
    pub const fn wdt_stg0(self) -> u32 { get(self.0, 29, 2) }
    pub const fn set_wdt_stg0(&mut self, value: u32) { set(&mut self.0, 29, 2, value) }
    pub const fn wdt_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_wdt_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Wdtconfig1(pub u32);

impl Wdtconfig1 {
    pub const fn set_wdt_divcnt_rst(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn wdt_clk_prescale(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_wdt_clk_prescale(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Wdtconfig2(pub u32);

impl Wdtconfig2 {
    pub const fn wdt_stg0_hold(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_wdt_stg0_hold(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Wdtconfig3(pub u32);

impl Wdtconfig3 {
    pub const fn wdt_stg1_hold(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_wdt_stg1_hold(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Wdtconfig4(pub u32);

impl Wdtconfig4 {
    pub const fn wdt_stg2_hold(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_wdt_stg2_hold(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Wdtconfig5(pub u32);

impl Wdtconfig5 {
    pub const fn wdt_stg3_hold(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_wdt_stg3_hold(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Wdtfeed(pub u32);

impl Wdtfeed {
    pub const fn set_wdt_feed(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Wdtwprotect(pub u32);

impl Wdtwprotect {
    pub const fn wdt_wkey(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_wdt_wkey(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Rtccalicfg(pub u32);

impl Rtccalicfg {
    pub const fn rtc_cali_start_cycling(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_rtc_cali_start_cycling(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn rtc_cali_clk_sel(self) -> u32 { get(self.0, 13, 2) }
    pub const fn set_rtc_cali_clk_sel(&mut self, value: u32) { set(&mut self.0, 13, 2, value) }
    pub const fn rtc_cali_rdy(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn rtc_cali_max(self) -> u32 { get(self.0, 16, 15) }
    pub const fn set_rtc_cali_max(&mut self, value: u32) { set(&mut self.0, 16, 15, value) }
    pub const fn rtc_cali_start(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_rtc_cali_start(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Rtccalicfg1(pub u32);

impl Rtccalicfg1 {
    pub const fn rtc_cali_cycling_data_vld(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn rtc_cali_value(self) -> u32 { get(self.0, 7, 25) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEnaTimers(pub u32);

impl IntEnaTimers {
    pub const fn t0_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_t0_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn wdt_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_wdt_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRawTimers(pub u32);

impl IntRawTimers {
    pub const fn t0_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_t0_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn wdt_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_wdt_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntStTimers(pub u32);

impl IntStTimers {
    pub const fn t0_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn wdt_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClrTimers(pub u32);

impl IntClrTimers {
    pub const fn set_t0_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_wdt_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Rtccalicfg2(pub u32);

impl Rtccalicfg2 {
    pub const fn rtc_cali_timeout(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn rtc_cali_timeout_rst_cnt(self) -> u32 { get(self.0, 3, 4) }
    pub const fn set_rtc_cali_timeout_rst_cnt(&mut self, value: u32) { set(&mut self.0, 3, 4, value) }
    pub const fn rtc_cali_timeout_thres(self) -> u32 { get(self.0, 7, 25) }
    pub const fn set_rtc_cali_timeout_thres(&mut self, value: u32) { set(&mut self.0, 7, 25, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct NtimersDate(pub u32);

impl NtimersDate {
    pub const fn ntimgs_date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_ntimgs_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Regclk(pub u32);

impl Regclk {
    pub const fn etm_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_etm_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn wdt_clk_is_active(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_wdt_clk_is_active(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn timer_clk_is_active(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_timer_clk_is_active(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

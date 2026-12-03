/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/lp_wdt_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct LpWdt {
    address: usize,
}

impl LpWdt {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn config0(self) -> Reg<Config0, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn config1(self) -> Reg<Config1, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn config2(self) -> Reg<Config2, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn config3(self) -> Reg<Config3, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn config4(self) -> Reg<Config4, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn feed(self) -> Reg<Feed, W> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn wprotect(self) -> Reg<Wprotect, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn swd_config(self) -> Reg<SwdConfig, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn swd_wprotect(self) -> Reg<SwdWprotect, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Config0(pub u32);

impl Config0 {
    pub const fn wdt_chip_reset_width(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_wdt_chip_reset_width(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn wdt_chip_reset_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_wdt_chip_reset_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn wdt_pause_in_slp(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_wdt_pause_in_slp(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn wdt_appcpu_reset_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_wdt_appcpu_reset_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn wdt_procpu_reset_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_wdt_procpu_reset_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn wdt_flashboot_mod_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_wdt_flashboot_mod_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn wdt_sys_reset_length(self) -> u32 { get(self.0, 13, 3) }
    pub const fn set_wdt_sys_reset_length(&mut self, value: u32) { set(&mut self.0, 13, 3, value) }
    pub const fn wdt_cpu_reset_length(self) -> u32 { get(self.0, 16, 3) }
    pub const fn set_wdt_cpu_reset_length(&mut self, value: u32) { set(&mut self.0, 16, 3, value) }
    pub const fn wdt_stg3(self) -> u32 { get(self.0, 19, 3) }
    pub const fn set_wdt_stg3(&mut self, value: u32) { set(&mut self.0, 19, 3, value) }
    pub const fn wdt_stg2(self) -> u32 { get(self.0, 22, 3) }
    pub const fn set_wdt_stg2(&mut self, value: u32) { set(&mut self.0, 22, 3, value) }
    pub const fn wdt_stg1(self) -> u32 { get(self.0, 25, 3) }
    pub const fn set_wdt_stg1(&mut self, value: u32) { set(&mut self.0, 25, 3, value) }
    pub const fn wdt_stg0(self) -> u32 { get(self.0, 28, 3) }
    pub const fn set_wdt_stg0(&mut self, value: u32) { set(&mut self.0, 28, 3, value) }
    pub const fn wdt_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_wdt_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Config1(pub u32);

impl Config1 {
    pub const fn wdt_stg0_hold(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_wdt_stg0_hold(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Config2(pub u32);

impl Config2 {
    pub const fn wdt_stg1_hold(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_wdt_stg1_hold(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Config3(pub u32);

impl Config3 {
    pub const fn wdt_stg2_hold(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_wdt_stg2_hold(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Config4(pub u32);

impl Config4 {
    pub const fn wdt_stg3_hold(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_wdt_stg3_hold(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Feed(pub u32);

impl Feed {
    pub const fn set_rtc_wdt_feed(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Wprotect(pub u32);

impl Wprotect {
    pub const fn wdt_wkey(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_wdt_wkey(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SwdConfig(pub u32);

impl SwdConfig {
    pub const fn swd_reset_flag(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn swd_auto_feed_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_swd_auto_feed_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_swd_rst_flag_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn swd_signal_width(self) -> u32 { get(self.0, 20, 10) }
    pub const fn set_swd_signal_width(&mut self, value: u32) { set(&mut self.0, 20, 10, value) }
    pub const fn swd_disable(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_swd_disable(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_swd_feed(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SwdWprotect(pub u32);

impl SwdWprotect {
    pub const fn swd_wkey(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_swd_wkey(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn super_wdt_int_raw(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_super_wdt_int_raw(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn lp_wdt_int_raw(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lp_wdt_int_raw(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn super_wdt_int_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn lp_wdt_int_st(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn super_wdt_int_ena(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_super_wdt_int_ena(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn lp_wdt_int_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lp_wdt_int_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_super_wdt_int_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_lp_wdt_int_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn lp_wdt_date(self) -> u32 { get(self.0, 0, 31) }
    pub const fn set_lp_wdt_date(&mut self, value: u32) { set(&mut self.0, 0, 31, value) }
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

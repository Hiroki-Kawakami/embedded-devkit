/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/lp_timer_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct LpTimer {
    address: usize,
}

impl LpTimer {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn tar_low(self, n: usize) -> Reg<TarLow, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x0 + n * 0x8) } }
    pub const fn tar_high(self, n: usize) -> Reg<TarHigh, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x4 + n * 0x8) } }
    pub const fn update(self) -> Reg<Update, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn main_buf_low(self, n: usize) -> Reg<MainBufLow, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x14 + n * 0x8) } }
    pub const fn main_buf_high(self, n: usize) -> Reg<MainBufHigh, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x18 + n * 0x8) } }
    pub const fn main_overflow(self) -> Reg<MainOverflow, W> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn lp_int_raw(self) -> Reg<LpIntRaw, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn lp_int_st(self) -> Reg<LpIntSt, R> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn lp_int_ena(self) -> Reg<LpIntEna, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn lp_int_clr(self) -> Reg<LpIntClr, W> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TarLow(pub u32);

impl TarLow {
    pub const fn main_timer_tar_low(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_main_timer_tar_low(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TarHigh(pub u32);

impl TarHigh {
    pub const fn main_timer_tar_high(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_main_timer_tar_high(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn set_main_timer_tar_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Update(pub u32);

impl Update {
    pub const fn set_main_timer_update(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn main_timer_xtal_off(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_main_timer_xtal_off(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn main_timer_sys_stall(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_main_timer_sys_stall(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn main_timer_sys_rst(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_main_timer_sys_rst(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MainBufLow(pub u32);

impl MainBufLow {
    pub const fn main_timer_buf_low(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MainBufHigh(pub u32);

impl MainBufHigh {
    pub const fn main_timer_buf_high(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MainOverflow(pub u32);

impl MainOverflow {
    pub const fn set_main_timer_alarm_load(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn overflow_raw(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_overflow_raw(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn soc_wakeup_int_raw(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_soc_wakeup_int_raw(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn overflow_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn soc_wakeup_int_st(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn overflow_ena(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_overflow_ena(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn soc_wakeup_int_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_soc_wakeup_int_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_overflow_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_soc_wakeup_int_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntRaw(pub u32);

impl LpIntRaw {
    pub const fn main_timer_overflow_lp_int_raw(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_main_timer_overflow_lp_int_raw(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn main_timer_lp_int_raw(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_main_timer_lp_int_raw(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntSt(pub u32);

impl LpIntSt {
    pub const fn main_timer_overflow_lp_int_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn main_timer_lp_int_st(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntEna(pub u32);

impl LpIntEna {
    pub const fn main_timer_overflow_lp_int_ena(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_main_timer_overflow_lp_int_ena(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn main_timer_lp_int_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_main_timer_lp_int_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntClr(pub u32);

impl LpIntClr {
    pub const fn set_main_timer_overflow_lp_int_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_main_timer_lp_int_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 31) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 31, value) }
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

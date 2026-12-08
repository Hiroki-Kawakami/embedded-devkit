/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/tsens_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Tsens {
    address: usize,
}

impl Tsens {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn ctrl(self) -> Reg<Ctrl, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn clk_conf(self) -> Reg<ClkConf, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn int_ena_w1ts(self) -> Reg<IntEnaW1ts, W> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn int_ena_w1tc(self) -> Reg<IntEnaW1tc, W> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn wakeup_ctrl(self) -> Reg<WakeupCtrl, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn sample_rate(self) -> Reg<SampleRate, RW> { unsafe { Reg::new(self.address + 0x28) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctrl(pub u32);

impl Ctrl {
    pub const fn out(self) -> u32 { get(self.0, 0, 8) }
    pub const fn ready(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn sample_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_sample_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn wakeup_mask(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_wakeup_mask(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn int_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_int_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn in_inv(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_in_inv(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn clk_div(self) -> u32 { get(self.0, 14, 8) }
    pub const fn set_clk_div(&mut self, value: u32) { set(&mut self.0, 14, 8, value) }
    pub const fn power_up(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_power_up(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn power_up_force(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_power_up_force(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn cocpu_tsens_wake_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cocpu_tsens_wake_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn cocpu_tsens_wake_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn cocpu_tsens_wake_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cocpu_tsens_wake_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_cocpu_tsens_wake_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkConf(pub u32);

impl ClkConf {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEnaW1ts(pub u32);

impl IntEnaW1ts {
    pub const fn set_cocpu_tsens_wake_int_ena_w1ts(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEnaW1tc(pub u32);

impl IntEnaW1tc {
    pub const fn set_cocpu_tsens_wake_int_ena_w1tc(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WakeupCtrl(pub u32);

impl WakeupCtrl {
    pub const fn wakeup_th_low(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_wakeup_th_low(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn wakeup_th_high(self) -> u32 { get(self.0, 14, 8) }
    pub const fn set_wakeup_th_high(&mut self, value: u32) { set(&mut self.0, 14, 8, value) }
    pub const fn wakeup_over_upper_th(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn wakeup_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_wakeup_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn wakeup_mode(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_wakeup_mode(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SampleRate(pub u32);

impl SampleRate {
    pub const fn sample_rate(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_sample_rate(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

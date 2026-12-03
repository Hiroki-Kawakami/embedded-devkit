/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/tee_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Tee {
    address: usize,
}

impl Tee {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn m_mode_ctrl(self, n: usize) -> Reg<MModeCtrl, RW> { assert!(n < 32); unsafe { Reg::new(self.address + 0x0 + n * 0x4) } }
    pub const fn clock_gate(self) -> Reg<ClockGate, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0xffc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MModeCtrl(pub u32);

impl MModeCtrl {
    pub const fn m_mode(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_m_mode(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClockGate(pub u32);

impl ClockGate {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date_reg(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date_reg(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

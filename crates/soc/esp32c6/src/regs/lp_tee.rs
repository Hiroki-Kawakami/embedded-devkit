/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/lp_tee_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct LpTee {
    address: usize,
}

impl LpTee {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn m0_mode_ctrl(self) -> Reg<M0ModeCtrl, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn clock_gate(self) -> Reg<ClockGate, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn force_acc_hp(self) -> Reg<ForceAccHp, RW> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0xfc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct M0ModeCtrl(pub u32);

impl M0ModeCtrl {
    pub const fn m0_mode(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_m0_mode(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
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
pub struct ForceAccHp(pub u32);

impl ForceAccHp {
    pub const fn force_acc_hpmem_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_acc_hpmem_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date_reg(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date_reg(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

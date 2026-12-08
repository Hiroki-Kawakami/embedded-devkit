/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/lp_i2c_ana_mst_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct LpI2cAnaMst {
    address: usize,
}

impl LpI2cAnaMst {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn i2c_ctrl(self, n: usize) -> Reg<I2cCtrl, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x0 + n * 0x4) } }
    pub const fn i2c_conf(self, n: usize) -> Reg<I2cConf, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x8 + n * 0x4) } }
    pub const fn i2c_burst_conf(self) -> Reg<I2cBurstConf, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn i2c_burst_status(self) -> Reg<I2cBurstStatus, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn ana_conf(self, n: usize) -> Reg<AnaConf, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x18 + n * 0x4) } }
    pub const fn i2c_ctrl1(self, n: usize) -> Reg<I2cCtrl1, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x24 + n * 0x4) } }
    pub const fn hw_i2c_ctrl(self) -> Reg<HwI2cCtrl, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn nouse(self) -> Reg<Nouse, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn clk160m(self) -> Reg<Clk160m, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x38) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2cCtrl(pub u32);

impl I2cCtrl {
    pub const fn i2c_ctrl(self) -> u32 { get(self.0, 0, 25) }
    pub const fn set_i2c_ctrl(&mut self, value: u32) { set(&mut self.0, 0, 25, value) }
    pub const fn i2c_busy(self) -> bool { get(self.0, 25, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2cConf(pub u32);

impl I2cConf {
    pub const fn i2c_conf(self) -> u32 { get(self.0, 0, 24) }
    pub const fn set_i2c_conf(&mut self, value: u32) { set(&mut self.0, 0, 24, value) }
    pub const fn i2c_status(self) -> u32 { get(self.0, 24, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2cBurstConf(pub u32);

impl I2cBurstConf {
    pub const fn i2c_mst_burst_ctrl(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_i2c_mst_burst_ctrl(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2cBurstStatus(pub u32);

impl I2cBurstStatus {
    pub const fn i2c_mst_burst_done(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn i2c_mst0_burst_err_flag(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn i2c_mst1_burst_err_flag(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn i2c_mst_burst_timeout_cnt(self) -> u32 { get(self.0, 20, 12) }
    pub const fn set_i2c_mst_burst_timeout_cnt(&mut self, value: u32) { set(&mut self.0, 20, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AnaConf(pub u32);

impl AnaConf {
    pub const fn ana_conf(self) -> u32 { get(self.0, 0, 24) }
    pub const fn set_ana_conf(&mut self, value: u32) { set(&mut self.0, 0, 24, value) }
    pub const fn ana_status(self) -> u32 { get(self.0, 24, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2cCtrl1(pub u32);

impl I2cCtrl1 {
    pub const fn i2c_scl_pulse_dur(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_i2c_scl_pulse_dur(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn i2c_sda_side_guard(self) -> u32 { get(self.0, 6, 5) }
    pub const fn set_i2c_sda_side_guard(&mut self, value: u32) { set(&mut self.0, 6, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HwI2cCtrl(pub u32);

impl HwI2cCtrl {
    pub const fn hw_i2c_scl_pulse_dur(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_hw_i2c_scl_pulse_dur(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn hw_i2c_sda_side_guard(self) -> u32 { get(self.0, 6, 5) }
    pub const fn set_hw_i2c_sda_side_guard(&mut self, value: u32) { set(&mut self.0, 6, 5, value) }
    pub const fn arbiter_dis(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_arbiter_dis(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Nouse(pub u32);

impl Nouse {
    pub const fn i2c_mst_nouse(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_i2c_mst_nouse(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Clk160m(pub u32);

impl Clk160m {
    pub const fn clk_i2c_mst_sel_160m(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_i2c_mst_sel_160m(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
    pub const fn i2c_mst_clk_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_i2c_mst_clk_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

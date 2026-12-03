/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/lp_i2c_ana_mst_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct LpI2cAnaMst {
    address: usize,
}

impl LpI2cAnaMst {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn i2c0_ctrl(self) -> Reg<I2c0Ctrl, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn i2c0_conf(self) -> Reg<I2c0Conf, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn i2c0_data(self) -> Reg<I2c0Data, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn ana_conf1(self) -> Reg<AnaConf1, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn nouse(self) -> Reg<Nouse, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn device_en(self) -> Reg<DeviceEn, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2c0Ctrl(pub u32);

impl I2c0Ctrl {
    pub const fn i2c0_ctrl(self) -> u32 { get(self.0, 0, 25) }
    pub const fn set_i2c0_ctrl(&mut self, value: u32) { set(&mut self.0, 0, 25, value) }
    pub const fn i2c0_busy(self) -> bool { get(self.0, 25, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2c0Conf(pub u32);

impl I2c0Conf {
    pub const fn i2c0_conf(self) -> u32 { get(self.0, 0, 24) }
    pub const fn set_i2c0_conf(&mut self, value: u32) { set(&mut self.0, 0, 24, value) }
    pub const fn i2c0_status(self) -> u32 { get(self.0, 24, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2c0Data(pub u32);

impl I2c0Data {
    pub const fn i2c0_rdata(self) -> u32 { get(self.0, 0, 8) }
    pub const fn i2c0_clk_sel(self) -> u32 { get(self.0, 8, 3) }
    pub const fn set_i2c0_clk_sel(&mut self, value: u32) { set(&mut self.0, 8, 3, value) }
    pub const fn i2c_mst_sel(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_i2c_mst_sel(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AnaConf1(pub u32);

impl AnaConf1 {
    pub const fn ana_conf1(self) -> u32 { get(self.0, 0, 24) }
    pub const fn set_ana_conf1(&mut self, value: u32) { set(&mut self.0, 0, 24, value) }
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
pub struct DeviceEn(pub u32);

impl DeviceEn {
    pub const fn i2c_device_en(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_i2c_device_en(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn i2c_mat_date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_i2c_mat_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
    pub const fn i2c_mat_clk_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_i2c_mat_clk_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

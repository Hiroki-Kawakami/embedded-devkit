/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/io_mux_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct IoMux {
    address: usize,
}

impl IoMux {
    pub const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn gpio(self, n: usize) -> Reg<Gpio, RW> { assert!(n < 55); unsafe { Reg::new(self.address + 0x4 + n * 0x4) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x104) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Gpio(pub u32);

impl Gpio {
    pub const fn slp_oe(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slp_oe(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn slp_sel(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_slp_sel(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn slp_pd(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_slp_pd(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn slp_pu(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slp_pu(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn slp_ie(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_slp_ie(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn slp_drv(self) -> u32 { get(self.0, 5, 2) }
    pub const fn set_slp_drv(&mut self, value: u32) { set(&mut self.0, 5, 2, value) }
    pub const fn fun_pd(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_fun_pd(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn fun_pu(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_fun_pu(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn fun_ie(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_fun_ie(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn fun_drv(self) -> u32 { get(self.0, 10, 2) }
    pub const fn set_fun_drv(&mut self, value: u32) { set(&mut self.0, 10, 2, value) }
    pub const fn mcu_sel(self) -> u32 { get(self.0, 12, 3) }
    pub const fn set_mcu_sel(&mut self, value: u32) { set(&mut self.0, 12, 3, value) }
    pub const fn filter_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_filter_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn reg_date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_reg_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

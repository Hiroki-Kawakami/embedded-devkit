/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/lp_iomux_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct LpIomux {
    address: usize,
}

impl LpIomux {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn clk_en(self) -> Reg<ClkEn, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn ver_date(self) -> Reg<VerDate, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn pad(self, n: usize) -> Reg<Pad, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x8 + n * 0x4) } }
    pub const fn pad120(self) -> Reg<Pad120, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn pad13(self) -> Reg<Pad13, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn pad14(self) -> Reg<Pad14, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn pad15(self) -> Reg<Pad15, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn ext_wakeup0_sel(self) -> Reg<ExtWakeup0Sel, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn lp_pad_hold(self) -> Reg<LpPadHold, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn lp_pad_hys(self) -> Reg<LpPadHys, RW> { unsafe { Reg::new(self.address + 0x50) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkEn(pub u32);

impl ClkEn {
    pub const fn reg_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VerDate(pub u32);

impl VerDate {
    pub const fn reg_ver_date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_reg_ver_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pad(pub u32);

impl Pad {
    pub const fn reg_pad_drv(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_reg_pad_drv(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn reg_pad_rde(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_pad_rde(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_pad_rue(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_pad_rue(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_pad_mux_sel(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_pad_mux_sel(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_pad_fun_sel(self) -> u32 { get(self.0, 5, 2) }
    pub const fn set_reg_pad_fun_sel(&mut self, value: u32) { set(&mut self.0, 5, 2, value) }
    pub const fn reg_pad_slp_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_reg_pad_slp_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn reg_pad_slp_ie(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_pad_slp_ie(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_pad_slp_oe(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_pad_slp_oe(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_pad_fun_ie(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_pad_fun_ie(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_pad_filter_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_pad_filter_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pad120(pub u32);

impl Pad120 {
    pub const fn reg_pad12_drv(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_reg_pad12_drv(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn reg_pad12_rde(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_pad12_rde(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_pad12_rue(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_pad12_rue(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_pad12_mux_sel(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_pad12_mux_sel(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_pad12_fun_sel(self) -> u32 { get(self.0, 5, 2) }
    pub const fn set_reg_pad12_fun_sel(&mut self, value: u32) { set(&mut self.0, 5, 2, value) }
    pub const fn reg_pad12_slp_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_reg_pad12_slp_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn reg_pad12_slp_ie(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_pad12_slp_ie(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_pad12_slp_oe(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_pad12_slp_oe(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_pad12_fun_ie(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_pad12_fun_ie(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_pad12_filter_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_pad12_filter_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pad13(pub u32);

impl Pad13 {
    pub const fn reg_pad13_drv(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_reg_pad13_drv(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn reg_pad13_rde(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_pad13_rde(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_pad13_rue(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_pad13_rue(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_pad13_mux_sel(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_pad13_mux_sel(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_pad13_fun_sel(self) -> u32 { get(self.0, 5, 2) }
    pub const fn set_reg_pad13_fun_sel(&mut self, value: u32) { set(&mut self.0, 5, 2, value) }
    pub const fn reg_pad13_slp_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_reg_pad13_slp_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn reg_pad13_slp_ie(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_pad13_slp_ie(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_pad13_slp_oe(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_pad13_slp_oe(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_pad13_fun_ie(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_pad13_fun_ie(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_pad13_filter_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_pad13_filter_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pad14(pub u32);

impl Pad14 {
    pub const fn reg_pad14_drv(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_reg_pad14_drv(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn reg_pad14_rde(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_pad14_rde(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_pad14_rue(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_pad14_rue(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_pad14_mux_sel(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_pad14_mux_sel(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_pad14_fun_sel(self) -> u32 { get(self.0, 5, 2) }
    pub const fn set_reg_pad14_fun_sel(&mut self, value: u32) { set(&mut self.0, 5, 2, value) }
    pub const fn reg_pad14_slp_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_reg_pad14_slp_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn reg_pad14_slp_ie(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_pad14_slp_ie(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_pad14_slp_oe(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_pad14_slp_oe(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_pad14_fun_ie(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_pad14_fun_ie(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_pad14_filter_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_pad14_filter_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pad15(pub u32);

impl Pad15 {
    pub const fn reg_pad15_drv(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_reg_pad15_drv(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn reg_pad15_rde(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_pad15_rde(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_pad15_rue(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_pad15_rue(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_pad15_mux_sel(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_pad15_mux_sel(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_pad15_fun_sel(self) -> u32 { get(self.0, 5, 2) }
    pub const fn set_reg_pad15_fun_sel(&mut self, value: u32) { set(&mut self.0, 5, 2, value) }
    pub const fn reg_pad15_slp_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_reg_pad15_slp_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn reg_pad15_slp_ie(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_pad15_slp_ie(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_pad15_slp_oe(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_pad15_slp_oe(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_pad15_fun_ie(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_pad15_fun_ie(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_pad15_filter_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_pad15_filter_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ExtWakeup0Sel(pub u32);

impl ExtWakeup0Sel {
    pub const fn reg_xtl_ext_ctr_sel(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_reg_xtl_ext_ctr_sel(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn reg_ext_wakeup0_sel(self) -> u32 { get(self.0, 5, 5) }
    pub const fn set_reg_ext_wakeup0_sel(&mut self, value: u32) { set(&mut self.0, 5, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpPadHold(pub u32);

impl LpPadHold {
    pub const fn reg_lp_gpio_hold(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_reg_lp_gpio_hold(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpPadHys(pub u32);

impl LpPadHys {
    pub const fn reg_lp_gpio_hys(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_reg_lp_gpio_hys(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

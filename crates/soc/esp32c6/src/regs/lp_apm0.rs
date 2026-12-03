/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/lp_apm0_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct LpApm0 {
    address: usize,
}

impl LpApm0 {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn region_filter_en(self) -> Reg<RegionFilterEn, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn region_addr_start(self, n: usize) -> Reg<RegionAddrStart, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x4 + n * 0xc) } }
    pub const fn region_addr_end(self, n: usize) -> Reg<RegionAddrEnd, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x8 + n * 0xc) } }
    pub const fn region_pms_attr(self, n: usize) -> Reg<RegionPmsAttr, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0xc + n * 0xc) } }
    pub const fn func_ctrl(self) -> Reg<FuncCtrl, RW> { unsafe { Reg::new(self.address + 0xc4) } }
    pub const fn m0_status(self) -> Reg<M0Status, R> { unsafe { Reg::new(self.address + 0xc8) } }
    pub const fn m0_status_clr(self) -> Reg<M0StatusClr, W> { unsafe { Reg::new(self.address + 0xcc) } }
    pub const fn m0_exception_info0(self) -> Reg<M0ExceptionInfo0, R> { unsafe { Reg::new(self.address + 0xd0) } }
    pub const fn m0_exception_info1(self) -> Reg<M0ExceptionInfo1, R> { unsafe { Reg::new(self.address + 0xd4) } }
    pub const fn int_en(self) -> Reg<IntEn, RW> { unsafe { Reg::new(self.address + 0xd8) } }
    pub const fn clock_gate(self) -> Reg<ClockGate, RW> { unsafe { Reg::new(self.address + 0xdc) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x7fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegionFilterEn(pub u32);

impl RegionFilterEn {
    pub const fn region_filter_en(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_region_filter_en(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegionAddrStart(pub u32);

impl RegionAddrStart {
    pub const fn region_addr_start(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_region_addr_start(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegionAddrEnd(pub u32);

impl RegionAddrEnd {
    pub const fn region_addr_end(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_region_addr_end(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegionPmsAttr(pub u32);

impl RegionPmsAttr {
    pub const fn region_r0_pms_x(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_region_r0_pms_x(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn region_r0_pms_w(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_region_r0_pms_w(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn region_r0_pms_r(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_region_r0_pms_r(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn region_r1_pms_x(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_region_r1_pms_x(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn region_r1_pms_w(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_region_r1_pms_w(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn region_r1_pms_r(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_region_r1_pms_r(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn region_r2_pms_x(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_region_r2_pms_x(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn region_r2_pms_w(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_region_r2_pms_w(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn region_r2_pms_r(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_region_r2_pms_r(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FuncCtrl(pub u32);

impl FuncCtrl {
    pub const fn m0_pms_func_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_m0_pms_func_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct M0Status(pub u32);

impl M0Status {
    pub const fn m0_exception_status(self) -> u32 { get(self.0, 0, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct M0StatusClr(pub u32);

impl M0StatusClr {
    pub const fn set_m0_region_status_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct M0ExceptionInfo0(pub u32);

impl M0ExceptionInfo0 {
    pub const fn m0_exception_region(self) -> u32 { get(self.0, 0, 4) }
    pub const fn m0_exception_mode(self) -> u32 { get(self.0, 16, 2) }
    pub const fn m0_exception_id(self) -> u32 { get(self.0, 18, 5) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct M0ExceptionInfo1(pub u32);

impl M0ExceptionInfo1 {
    pub const fn m0_exception_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEn(pub u32);

impl IntEn {
    pub const fn m0_apm_int_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_m0_apm_int_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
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
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

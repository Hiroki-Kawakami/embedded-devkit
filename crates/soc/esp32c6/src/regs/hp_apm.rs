/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/hp_apm_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct HpApm {
    address: usize,
}

impl HpApm {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn region_filter_en(self) -> Reg<RegionFilterEn, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn region_addr_start(self, n: usize) -> Reg<RegionAddrStart, RW> { assert!(n < 16); unsafe { Reg::new(self.address + 0x4 + n * 0xc) } }
    pub const fn region_addr_end(self, n: usize) -> Reg<RegionAddrEnd, RW> { assert!(n < 16); unsafe { Reg::new(self.address + 0x8 + n * 0xc) } }
    pub const fn region_pms_attr(self, n: usize) -> Reg<RegionPmsAttr, RW> { assert!(n < 16); unsafe { Reg::new(self.address + 0xc + n * 0xc) } }
    pub const fn func_ctrl(self) -> Reg<FuncCtrl, RW> { unsafe { Reg::new(self.address + 0xc4) } }
    pub const fn m_status(self, n: usize) -> Reg<MStatus, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0xc8 + n * 0x10) } }
    pub const fn m_status_clr(self, n: usize) -> Reg<MStatusClr, W> { assert!(n < 4); unsafe { Reg::new(self.address + 0xcc + n * 0x10) } }
    pub const fn m_exception_info0(self, n: usize) -> Reg<MExceptionInfo0, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0xd0 + n * 0x10) } }
    pub const fn m_exception_info1(self, n: usize) -> Reg<MExceptionInfo1, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0xd4 + n * 0x10) } }
    pub const fn int_en(self) -> Reg<IntEn, RW> { unsafe { Reg::new(self.address + 0x108) } }
    pub const fn clock_gate(self) -> Reg<ClockGate, RW> { unsafe { Reg::new(self.address + 0x10c) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x7fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegionFilterEn(pub u32);

impl RegionFilterEn {
    pub const fn region_filter_en(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_region_filter_en(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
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
    pub const fn m1_pms_func_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_m1_pms_func_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn m2_pms_func_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_m2_pms_func_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn m3_pms_func_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_m3_pms_func_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MStatus(pub u32);

impl MStatus {
    pub const fn m_exception_status(self) -> u32 { get(self.0, 0, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MStatusClr(pub u32);

impl MStatusClr {
    pub const fn set_m_region_status_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MExceptionInfo0(pub u32);

impl MExceptionInfo0 {
    pub const fn m_exception_region(self) -> u32 { get(self.0, 0, 16) }
    pub const fn m_exception_mode(self) -> u32 { get(self.0, 16, 2) }
    pub const fn m_exception_id(self) -> u32 { get(self.0, 18, 5) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MExceptionInfo1(pub u32);

impl MExceptionInfo1 {
    pub const fn m_exception_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEn(pub u32);

impl IntEn {
    pub const fn m0_apm_int_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_m0_apm_int_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn m1_apm_int_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_m1_apm_int_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn m2_apm_int_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_m2_apm_int_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn m3_apm_int_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_m3_apm_int_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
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

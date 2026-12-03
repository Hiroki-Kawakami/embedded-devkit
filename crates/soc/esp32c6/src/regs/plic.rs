/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/plic_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Plic {
    address: usize,
}

impl Plic {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn mxint_enable(self) -> Reg<MxintEnable, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn mxint_type(self) -> Reg<MxintType, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn mxint_clear(self) -> Reg<MxintClear, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn emip_status(self) -> Reg<EmipStatus, R> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn mxint_pri(self, n: usize) -> Reg<MxintPri, RW> { assert!(n < 32); unsafe { Reg::new(self.address + 0x10 + n * 0x4) } }
    pub const fn mxint_thresh(self) -> Reg<MxintThresh, RW> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn mxint_claim(self) -> Reg<MxintClaim, RW> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn uxint_enable(self) -> Reg<UxintEnable, RW> { unsafe { Reg::new(self.address + 0x400) } }
    pub const fn uxint_type(self) -> Reg<UxintType, RW> { unsafe { Reg::new(self.address + 0x404) } }
    pub const fn uxint_clear(self) -> Reg<UxintClear, RW> { unsafe { Reg::new(self.address + 0x408) } }
    pub const fn euip_status(self) -> Reg<EuipStatus, R> { unsafe { Reg::new(self.address + 0x40c) } }
    pub const fn uxint_pri(self, n: usize) -> Reg<UxintPri, RW> { assert!(n < 32); unsafe { Reg::new(self.address + 0x410 + n * 0x4) } }
    pub const fn uxint_thresh(self) -> Reg<UxintThresh, RW> { unsafe { Reg::new(self.address + 0x490) } }
    pub const fn uxint_claim(self) -> Reg<UxintClaim, RW> { unsafe { Reg::new(self.address + 0x494) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MxintEnable(pub u32);

impl MxintEnable {
    pub const fn cpu_mxint_enable(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_cpu_mxint_enable(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MxintType(pub u32);

impl MxintType {
    pub const fn cpu_mxint_type(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_cpu_mxint_type(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MxintClear(pub u32);

impl MxintClear {
    pub const fn cpu_mxint_clear(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_cpu_mxint_clear(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EmipStatus(pub u32);

impl EmipStatus {
    pub const fn cpu_eip_status(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MxintPri(pub u32);

impl MxintPri {
    pub const fn cpu_mxint_pri(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_cpu_mxint_pri(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MxintThresh(pub u32);

impl MxintThresh {
    pub const fn cpu_mxint_thresh(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_cpu_mxint_thresh(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MxintClaim(pub u32);

impl MxintClaim {
    pub const fn lp_intr_flag(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_lp_intr_flag(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UxintEnable(pub u32);

impl UxintEnable {
    pub const fn cpu_uxint_enable(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_cpu_uxint_enable(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UxintType(pub u32);

impl UxintType {
    pub const fn cpu_uxint_type(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_cpu_uxint_type(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UxintClear(pub u32);

impl UxintClear {
    pub const fn cpu_uxint_clear(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_cpu_uxint_clear(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EuipStatus(pub u32);

impl EuipStatus {
    pub const fn cpu_eip_status(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UxintPri(pub u32);

impl UxintPri {
    pub const fn cpu_uxint_pri(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_cpu_uxint_pri(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UxintThresh(pub u32);

impl UxintThresh {
    pub const fn cpu_uxint_thresh(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_cpu_uxint_thresh(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UxintClaim(pub u32);

impl UxintClaim {
    pub const fn cpu_uxint_claim(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_cpu_uxint_claim(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

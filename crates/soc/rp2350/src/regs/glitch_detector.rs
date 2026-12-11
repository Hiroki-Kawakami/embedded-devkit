/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct GlitchDetector {
    address: usize,
}

impl GlitchDetector {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn arm(self) -> Reg<Arm, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn disarm(self) -> Reg<Disarm, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn sensitivity(self) -> Reg<Sensitivity, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn lock(self) -> Reg<Lock, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn trig_status(self) -> Reg<TrigStatus, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn trig_force(self) -> Reg<TrigForce, RW> { unsafe { Reg::new(self.address + 0x14) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Arm(pub u32);

impl Arm {
    pub const fn arm(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_arm(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Disarm(pub u32);

impl Disarm {
    pub const fn disarm(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_disarm(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Sensitivity(pub u32);

impl Sensitivity {
    pub const fn det0(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_det0(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn det1(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_det1(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn det2(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_det2(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn det3(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_det3(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn det0_inv(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_det0_inv(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn det1_inv(self) -> u32 { get(self.0, 10, 2) }
    pub const fn set_det1_inv(&mut self, value: u32) { set(&mut self.0, 10, 2, value) }
    pub const fn det2_inv(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_det2_inv(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn det3_inv(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_det3_inv(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn default(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_default(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Lock(pub u32);

impl Lock {
    pub const fn lock(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_lock(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TrigStatus(pub u32);

impl TrigStatus {
    pub const fn det0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_det0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn det1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_det1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn det2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_det2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn det3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_det3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TrigForce(pub u32);

impl TrigForce {
    pub const fn trig_force(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_trig_force(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

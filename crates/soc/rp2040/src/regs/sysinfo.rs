/*
 * SPDX-License-Identifier: BSD-3-Clause
 * Copyright (c) 2021 Raspberry Pi Ltd.
 *
 * Generated from RP2040.svd of pico-sdk 2.3.1.
 */

use devkit_core::reg::{R, Reg, get};

#[derive(Clone, Copy)]
pub struct Sysinfo {
    address: usize,
}

impl Sysinfo {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn chip_id(self) -> Reg<ChipId, R> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn platform(self) -> Reg<Platform, R> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn gitref_rp2040(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x40) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChipId(pub u32);

impl ChipId {
    pub const fn manufacturer(self) -> u32 { get(self.0, 0, 12) }
    pub const fn part(self) -> u32 { get(self.0, 12, 16) }
    pub const fn revision(self) -> u32 { get(self.0, 28, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Platform(pub u32);

impl Platform {
    pub const fn fpga(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn asic(self) -> bool { get(self.0, 1, 1) != 0 }
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, Reg, get};

#[derive(Clone, Copy)]
pub struct Sysinfo {
    address: usize,
}

impl Sysinfo {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn chip_id(self) -> Reg<ChipId, R> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn package_sel(self) -> Reg<PackageSel, R> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn platform(self) -> Reg<Platform, R> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn gitref_rp2350(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x14) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChipId(pub u32);

impl ChipId {
    pub const fn stop_bit(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn manufacturer(self) -> u32 { get(self.0, 1, 11) }
    pub const fn part(self) -> u32 { get(self.0, 12, 16) }
    pub const fn revision(self) -> u32 { get(self.0, 28, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PackageSel(pub u32);

impl PackageSel {
    pub const fn package_sel(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Platform(pub u32);

impl Platform {
    pub const fn fpga(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn asic(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn hdlsim(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn batchsim(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gatesim(self) -> bool { get(self.0, 4, 1) != 0 }
}

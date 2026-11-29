/*
 * SPDX-License-Identifier: BSD-3-Clause
 * Copyright (c) 2021 Raspberry Pi Ltd.
 *
 * Generated from RP2040.svd of pico-sdk 2.3.1.
 */

use devkit_core::reg::{R, Reg, get};

#[derive(Clone, Copy)]
pub struct Tbman {
    address: usize,
}

impl Tbman {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn platform(self) -> Reg<Platform, R> { unsafe { Reg::new(self.address + 0x0) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Platform(pub u32);

impl Platform {
    pub const fn asic(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn fpga(self) -> bool { get(self.0, 1, 1) != 0 }
}

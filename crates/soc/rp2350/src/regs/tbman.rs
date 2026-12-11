/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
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
    pub const fn hdlsim(self) -> bool { get(self.0, 2, 1) != 0 }
}

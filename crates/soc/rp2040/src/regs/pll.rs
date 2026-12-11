/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2040.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Pll {
    address: usize,
}

impl Pll {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn cs(self) -> Reg<Cs, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn pwr(self) -> Reg<Pwr, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn fbdiv_int(self) -> Reg<FbdivInt, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn prim(self) -> Reg<Prim, RW> { unsafe { Reg::new(self.address + 0xc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cs(pub u32);

impl Cs {
    pub const fn refdiv(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_refdiv(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn bypass(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_bypass(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn lock(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pwr(pub u32);

impl Pwr {
    pub const fn pd(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_pd(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn dsmpd(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_dsmpd(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn postdivpd(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_postdivpd(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn vcopd(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_vcopd(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FbdivInt(pub u32);

impl FbdivInt {
    pub const fn fbdiv_int(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_fbdiv_int(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Prim(pub u32);

impl Prim {
    pub const fn postdiv2(self) -> u32 { get(self.0, 12, 3) }
    pub const fn set_postdiv2(&mut self, value: u32) { set(&mut self.0, 12, 3, value) }
    pub const fn postdiv1(self) -> u32 { get(self.0, 16, 3) }
    pub const fn set_postdiv1(&mut self, value: u32) { set(&mut self.0, 16, 3, value) }
}

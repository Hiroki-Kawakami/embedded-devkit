/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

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
    pub const fn intr(self) -> Reg<Intr, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn inte(self) -> Reg<Inte, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn intf(self) -> Reg<Intf, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn ints(self) -> Reg<Ints, R> { unsafe { Reg::new(self.address + 0x1c) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cs(pub u32);

impl Cs {
    pub const fn refdiv(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_refdiv(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn bypass(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_bypass(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn lock_n(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_lock_n(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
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

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr(pub u32);

impl Intr {
    pub const fn lock_n_sticky(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lock_n_sticky(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Inte(pub u32);

impl Inte {
    pub const fn lock_n_sticky(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lock_n_sticky(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intf(pub u32);

impl Intf {
    pub const fn lock_n_sticky(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lock_n_sticky(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ints(pub u32);

impl Ints {
    pub const fn lock_n_sticky(self) -> bool { get(self.0, 0, 1) != 0 }
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct HstxCtrl {
    address: usize,
}

impl HstxCtrl {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn csr(self) -> Reg<Csr, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn bit(self, n: usize) -> Reg<Bit, RW> { assert!(n < 8); unsafe { Reg::new(self.address + 0x4 + n * 0x4) } }
    pub const fn expand_shift(self) -> Reg<ExpandShift, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn expand_tmds(self) -> Reg<ExpandTmds, RW> { unsafe { Reg::new(self.address + 0x28) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Csr(pub u32);

impl Csr {
    pub const fn en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn expand_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_expand_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn coupled_mode(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_coupled_mode(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn coupled_sel(self) -> u32 { get(self.0, 5, 2) }
    pub const fn set_coupled_sel(&mut self, value: u32) { set(&mut self.0, 5, 2, value) }
    pub const fn shift(self) -> u32 { get(self.0, 8, 5) }
    pub const fn set_shift(&mut self, value: u32) { set(&mut self.0, 8, 5, value) }
    pub const fn n_shifts(self) -> u32 { get(self.0, 16, 5) }
    pub const fn set_n_shifts(&mut self, value: u32) { set(&mut self.0, 16, 5, value) }
    pub const fn clkphase(self) -> u32 { get(self.0, 24, 4) }
    pub const fn set_clkphase(&mut self, value: u32) { set(&mut self.0, 24, 4, value) }
    pub const fn clkdiv(self) -> u32 { get(self.0, 28, 4) }
    pub const fn set_clkdiv(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bit(pub u32);

impl Bit {
    pub const fn sel_p(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_sel_p(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn sel_n(self) -> u32 { get(self.0, 8, 5) }
    pub const fn set_sel_n(&mut self, value: u32) { set(&mut self.0, 8, 5, value) }
    pub const fn inv(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_inv(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn clk(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_clk(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ExpandShift(pub u32);

impl ExpandShift {
    pub const fn raw_shift(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_raw_shift(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn raw_n_shifts(self) -> u32 { get(self.0, 8, 5) }
    pub const fn set_raw_n_shifts(&mut self, value: u32) { set(&mut self.0, 8, 5, value) }
    pub const fn enc_shift(self) -> u32 { get(self.0, 16, 5) }
    pub const fn set_enc_shift(&mut self, value: u32) { set(&mut self.0, 16, 5, value) }
    pub const fn enc_n_shifts(self) -> u32 { get(self.0, 24, 5) }
    pub const fn set_enc_n_shifts(&mut self, value: u32) { set(&mut self.0, 24, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ExpandTmds(pub u32);

impl ExpandTmds {
    pub const fn l0_rot(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_l0_rot(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn l0_nbits(self) -> u32 { get(self.0, 5, 3) }
    pub const fn set_l0_nbits(&mut self, value: u32) { set(&mut self.0, 5, 3, value) }
    pub const fn l1_rot(self) -> u32 { get(self.0, 8, 5) }
    pub const fn set_l1_rot(&mut self, value: u32) { set(&mut self.0, 8, 5, value) }
    pub const fn l1_nbits(self) -> u32 { get(self.0, 13, 3) }
    pub const fn set_l1_nbits(&mut self, value: u32) { set(&mut self.0, 13, 3, value) }
    pub const fn l2_rot(self) -> u32 { get(self.0, 16, 5) }
    pub const fn set_l2_rot(&mut self, value: u32) { set(&mut self.0, 16, 5, value) }
    pub const fn l2_nbits(self) -> u32 { get(self.0, 21, 3) }
    pub const fn set_l2_nbits(&mut self, value: u32) { set(&mut self.0, 21, 3, value) }
}

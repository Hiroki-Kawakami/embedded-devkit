/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2040.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct VregAndChipReset {
    address: usize,
}

impl VregAndChipReset {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn vreg(self) -> Reg<Vreg, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn bod(self) -> Reg<Bod, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn chip_reset(self) -> Reg<ChipReset, RW> { unsafe { Reg::new(self.address + 0x8) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Vreg(pub u32);

impl Vreg {
    pub const fn en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn hiz(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_hiz(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn vsel(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_vsel(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn rok(self) -> bool { get(self.0, 12, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bod(pub u32);

impl Bod {
    pub const fn en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn vsel(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_vsel(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChipReset(pub u32);

impl ChipReset {
    pub const fn had_por(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn had_run(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn had_psm_restart(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn psm_restart_flag(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_psm_restart_flag(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

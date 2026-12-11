/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2040.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Spi {
    address: usize,
}

impl Spi {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn cr0(self) -> Reg<Cr0, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn cr1(self) -> Reg<Cr1, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn dr(self) -> Reg<Dr, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn sr(self) -> Reg<Sr, R> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn cpsr(self) -> Reg<Cpsr, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn imsc(self) -> Reg<Imsc, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn ris(self) -> Reg<Ris, R> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn mis(self) -> Reg<Mis, R> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn icr(self) -> Reg<Icr, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn dmacr(self) -> Reg<Dmacr, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn periphid0(self) -> Reg<Periphid0, R> { unsafe { Reg::new(self.address + 0xfe0) } }
    pub const fn periphid1(self) -> Reg<Periphid1, R> { unsafe { Reg::new(self.address + 0xfe4) } }
    pub const fn periphid2(self) -> Reg<Periphid2, R> { unsafe { Reg::new(self.address + 0xfe8) } }
    pub const fn periphid3(self) -> Reg<Periphid3, R> { unsafe { Reg::new(self.address + 0xfec) } }
    pub const fn pcellid(self, n: usize) -> Reg<Pcellid, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0xff0 + n * 0x4) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cr0(pub u32);

impl Cr0 {
    pub const fn dss(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_dss(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn frf(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_frf(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn spo(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_spo(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sph(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sph(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn scr(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_scr(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cr1(pub u32);

impl Cr1 {
    pub const fn lbm(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lbm(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn sse(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sse(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ms(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ms(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sod(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sod(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dr(pub u32);

impl Dr {
    pub const fn data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_data(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Sr(pub u32);

impl Sr {
    pub const fn tfe(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn tnf(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn rne(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn rff(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn bsy(self) -> bool { get(self.0, 4, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cpsr(pub u32);

impl Cpsr {
    pub const fn cpsdvsr(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_cpsdvsr(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Imsc(pub u32);

impl Imsc {
    pub const fn rorim(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rorim(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rtim(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rtim(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rxim(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rxim(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn txim(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_txim(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ris(pub u32);

impl Ris {
    pub const fn rorris(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn rtris(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn rxris(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn txris(self) -> bool { get(self.0, 3, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Mis(pub u32);

impl Mis {
    pub const fn rormis(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn rtmis(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn rxmis(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn txmis(self) -> bool { get(self.0, 3, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Icr(pub u32);

impl Icr {
    pub const fn roric(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_roric(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rtic(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rtic(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dmacr(pub u32);

impl Dmacr {
    pub const fn rxdmae(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rxdmae(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn txdmae(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_txdmae(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Periphid0(pub u32);

impl Periphid0 {
    pub const fn partnumber0(self) -> u32 { get(self.0, 0, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Periphid1(pub u32);

impl Periphid1 {
    pub const fn partnumber1(self) -> u32 { get(self.0, 0, 4) }
    pub const fn designer0(self) -> u32 { get(self.0, 4, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Periphid2(pub u32);

impl Periphid2 {
    pub const fn designer1(self) -> u32 { get(self.0, 0, 4) }
    pub const fn revision(self) -> u32 { get(self.0, 4, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Periphid3(pub u32);

impl Periphid3 {
    pub const fn configuration(self) -> u32 { get(self.0, 0, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pcellid(pub u32);

impl Pcellid {
    pub const fn pcellid(self) -> u32 { get(self.0, 0, 8) }
}

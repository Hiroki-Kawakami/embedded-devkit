/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2040.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Uart {
    address: usize,
}

impl Uart {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn dr(self) -> Reg<Dr, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn rsr(self) -> Reg<Rsr, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn fr(self) -> Reg<Fr, R> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn ilpr(self) -> Reg<Ilpr, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn ibrd(self) -> Reg<Ibrd, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn fbrd(self) -> Reg<Fbrd, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn lcr_h(self) -> Reg<LcrH, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn cr(self) -> Reg<Cr, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn ifls(self) -> Reg<Ifls, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn imsc(self) -> Reg<Imsc, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn ris(self) -> Reg<Ris, R> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn mis(self) -> Reg<Mis, R> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn icr(self) -> Reg<Icr, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn dmacr(self) -> Reg<Dmacr, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn periphid0(self) -> Reg<Periphid0, R> { unsafe { Reg::new(self.address + 0xfe0) } }
    pub const fn periphid1(self) -> Reg<Periphid1, R> { unsafe { Reg::new(self.address + 0xfe4) } }
    pub const fn periphid2(self) -> Reg<Periphid2, R> { unsafe { Reg::new(self.address + 0xfe8) } }
    pub const fn periphid3(self) -> Reg<Periphid3, R> { unsafe { Reg::new(self.address + 0xfec) } }
    pub const fn pcellid(self, n: usize) -> Reg<Pcellid, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0xff0 + n * 0x4) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dr(pub u32);

impl Dr {
    pub const fn data(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_data(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn fe(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn pe(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn be(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn oe(self) -> bool { get(self.0, 11, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Rsr(pub u32);

impl Rsr {
    pub const fn fe(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_fe(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn pe(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_pe(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn be(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_be(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn oe(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_oe(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Fr(pub u32);

impl Fr {
    pub const fn cts(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn dsr(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn dcd(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn busy(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn rxfe(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn txff(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn rxff(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn txfe(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn ri(self) -> bool { get(self.0, 8, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ilpr(pub u32);

impl Ilpr {
    pub const fn ilpdvsr(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_ilpdvsr(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ibrd(pub u32);

impl Ibrd {
    pub const fn baud_divint(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_baud_divint(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Fbrd(pub u32);

impl Fbrd {
    pub const fn baud_divfrac(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_baud_divfrac(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LcrH(pub u32);

impl LcrH {
    pub const fn brk(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_brk(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn pen(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_pen(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn eps(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_eps(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn stp2(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_stp2(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn fen(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_fen(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn wlen(self) -> u32 { get(self.0, 5, 2) }
    pub const fn set_wlen(&mut self, value: u32) { set(&mut self.0, 5, 2, value) }
    pub const fn sps(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sps(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cr(pub u32);

impl Cr {
    pub const fn uarten(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_uarten(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn siren(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_siren(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn sirlp(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_sirlp(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn lbe(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_lbe(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn txe(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_txe(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn rxe(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_rxe(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn dtr(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_dtr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn rts(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_rts(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn out1(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_out1(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn out2(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_out2(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn rtsen(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_rtsen(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ctsen(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_ctsen(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ifls(pub u32);

impl Ifls {
    pub const fn txiflsel(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_txiflsel(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn rxiflsel(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_rxiflsel(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Imsc(pub u32);

impl Imsc {
    pub const fn rimim(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rimim(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ctsmim(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ctsmim(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn dcdmim(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_dcdmim(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn dsrmim(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_dsrmim(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn rxim(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_rxim(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn txim(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_txim(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn rtim(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_rtim(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn feim(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_feim(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn peim(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_peim(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn beim(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_beim(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn oeim(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_oeim(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ris(pub u32);

impl Ris {
    pub const fn rirmis(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn ctsrmis(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn dcdrmis(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn dsrrmis(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn rxris(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn txris(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn rtris(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn feris(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn peris(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn beris(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn oeris(self) -> bool { get(self.0, 10, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Mis(pub u32);

impl Mis {
    pub const fn rimmis(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn ctsmmis(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn dcdmmis(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn dsrmmis(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn rxmis(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn txmis(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn rtmis(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn femis(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn pemis(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn bemis(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn oemis(self) -> bool { get(self.0, 10, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Icr(pub u32);

impl Icr {
    pub const fn rimic(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rimic(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ctsmic(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ctsmic(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn dcdmic(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_dcdmic(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn dsrmic(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_dsrmic(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn rxic(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_rxic(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn txic(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_txic(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn rtic(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_rtic(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn feic(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_feic(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn peic(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_peic(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn beic(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_beic(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn oeic(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_oeic(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dmacr(pub u32);

impl Dmacr {
    pub const fn rxdmae(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rxdmae(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn txdmae(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_txdmae(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn dmaonerr(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_dmaonerr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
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

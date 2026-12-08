/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/i3c_slv_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct I3cSlv {
    address: usize,
}

impl I3cSlv {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn config(self) -> Reg<Config, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn status(self) -> Reg<Status, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn ctrl(self) -> Reg<Ctrl, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn intset(self) -> Reg<Intset, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn intclr(self) -> Reg<Intclr, W> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn intmasked(self) -> Reg<Intmasked, R> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn datactrl(self) -> Reg<Datactrl, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn wdatab(self) -> Reg<Wdatab, W> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn wdatabe(self) -> Reg<Wdatabe, W> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn rdarab(self) -> Reg<Rdarab, R> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn rdatah(self) -> Reg<Rdatah, R> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn capabilities2(self) -> Reg<Capabilities2, R> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn capabilities(self) -> Reg<Capabilities, R> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn idpartno(self) -> Reg<Idpartno, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn idext(self) -> Reg<Idext, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn vendorid(self) -> Reg<Vendorid, RW> { unsafe { Reg::new(self.address + 0x74) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Config(pub u32);

impl Config {
    pub const fn slvena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slvena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nack(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nack(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn matchss(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_matchss(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn s0ignore(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_s0ignore(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ddrok(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ddrok(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn idrand(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_idrand(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn offline(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_offline(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn bamatch(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_bamatch(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn saddr(self) -> u32 { get(self.0, 25, 7) }
    pub const fn set_saddr(&mut self, value: u32) { set(&mut self.0, 25, 7, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status(pub u32);

impl Status {
    pub const fn stnotstop(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn stmsg(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn stccch(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn streqrd(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn streqwr(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn stdaa(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn sthdr(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn start(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_start(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn matched(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_matched(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn stop(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_stop(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn rxpend(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn txnotfull(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn dachg(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_dachg(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ccc(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ccc(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn errwarn(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn hdrmatch(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_hdrmatch(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctrl(pub u32);

impl Ctrl {
    pub const fn slv_event(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_slv_event(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn extdata(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_extdata(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mapidx(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_mapidx(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn ibidata(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_ibidata(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn pendint(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_pendint(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn actstate(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_actstate(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn vendinfo(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_vendinfo(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intset(pub u32);

impl Intset {
    pub const fn stop_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_stop_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn rxpend_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_rxpend_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn txsend_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_txsend_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intclr(pub u32);

impl Intclr {
    pub const fn set_stop_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_rxpend_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_txsend_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intmasked(pub u32);

impl Intmasked {
    pub const fn stop_mask(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn rxpend_mask(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn txsend_mask(self) -> bool { get(self.0, 12, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Datactrl(pub u32);

impl Datactrl {
    pub const fn set_flushtb(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_flushfb(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_unlock(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn txtrig(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_txtrig(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn rxtrig(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_rxtrig(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn txcount(self) -> u32 { get(self.0, 16, 5) }
    pub const fn rxcount(self) -> u32 { get(self.0, 24, 5) }
    pub const fn txfull(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn rxempty(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Wdatab(pub u32);

impl Wdatab {
    pub const fn set_wdatab(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn set_wdata_end(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Wdatabe(pub u32);

impl Wdatabe {
    pub const fn set_wdatabe(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Rdarab(pub u32);

impl Rdarab {
    pub const fn data0(self) -> u32 { get(self.0, 0, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Rdatah(pub u32);

impl Rdatah {
    pub const fn data_lsb(self) -> u32 { get(self.0, 0, 8) }
    pub const fn data_msb(self) -> u32 { get(self.0, 8, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Capabilities2(pub u32);

impl Capabilities2 {
    pub const fn capablities2(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Capabilities(pub u32);

impl Capabilities {
    pub const fn capablities(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Idpartno(pub u32);

impl Idpartno {
    pub const fn partno(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_partno(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Idext(pub u32);

impl Idext {
    pub const fn idext(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_idext(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Vendorid(pub u32);

impl Vendorid {
    pub const fn vid(self) -> u32 { get(self.0, 0, 15) }
    pub const fn set_vid(&mut self, value: u32) { set(&mut self.0, 0, 15, value) }
}

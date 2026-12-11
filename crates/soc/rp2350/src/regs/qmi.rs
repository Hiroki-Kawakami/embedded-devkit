/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, W, get, set};

#[derive(Clone, Copy)]
pub struct Qmi {
    address: usize,
}

impl Qmi {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn direct_csr(self) -> Reg<DirectCsr, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn direct_tx(self) -> Reg<DirectTx, W> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn direct_rx(self) -> Reg<DirectRx, R> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn m_timing(self, n: usize) -> Reg<MTiming, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xc + n * 0x14) } }
    pub const fn m_rfmt(self, n: usize) -> Reg<MRfmt, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x10 + n * 0x14) } }
    pub const fn m_rcmd(self, n: usize) -> Reg<MRcmd, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x14 + n * 0x14) } }
    pub const fn m_wfmt(self, n: usize) -> Reg<MWfmt, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x18 + n * 0x14) } }
    pub const fn m_wcmd(self, n: usize) -> Reg<MWcmd, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x1c + n * 0x14) } }
    pub const fn atrans(self, n: usize) -> Reg<Atrans, RW> { assert!(n < 8); unsafe { Reg::new(self.address + 0x34 + n * 0x4) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DirectCsr(pub u32);

impl DirectCsr {
    pub const fn en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn busy(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn assert_cs0n(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_assert_cs0n(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn assert_cs1n(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_assert_cs1n(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn auto_cs0n(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_auto_cs0n(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn auto_cs1n(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_auto_cs1n(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn txfull(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn txempty(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn txlevel(self) -> u32 { get(self.0, 12, 3) }
    pub const fn rxempty(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn rxfull(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn rxlevel(self) -> u32 { get(self.0, 18, 3) }
    pub const fn clkdiv(self) -> u32 { get(self.0, 22, 8) }
    pub const fn set_clkdiv(&mut self, value: u32) { set(&mut self.0, 22, 8, value) }
    pub const fn rxdelay(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_rxdelay(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DirectTx(pub u32);

impl DirectTx {
    pub const fn set_data(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn set_iwidth(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn set_dwidth(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_oe(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_nopush(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DirectRx(pub u32);

impl DirectRx {
    pub const fn direct_rx(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MTiming(pub u32);

impl MTiming {
    pub const fn clkdiv(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_clkdiv(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn rxdelay(self) -> u32 { get(self.0, 8, 3) }
    pub const fn set_rxdelay(&mut self, value: u32) { set(&mut self.0, 8, 3, value) }
    pub const fn min_deselect(self) -> u32 { get(self.0, 12, 5) }
    pub const fn set_min_deselect(&mut self, value: u32) { set(&mut self.0, 12, 5, value) }
    pub const fn max_select(self) -> u32 { get(self.0, 17, 6) }
    pub const fn set_max_select(&mut self, value: u32) { set(&mut self.0, 17, 6, value) }
    pub const fn select_hold(self) -> u32 { get(self.0, 23, 2) }
    pub const fn set_select_hold(&mut self, value: u32) { set(&mut self.0, 23, 2, value) }
    pub const fn select_setup(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_select_setup(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn pagebreak(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_pagebreak(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
    pub const fn cooldown(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_cooldown(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MRfmt(pub u32);

impl MRfmt {
    pub const fn prefix_width(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_prefix_width(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn addr_width(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_addr_width(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn suffix_width(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_suffix_width(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn dummy_width(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_dummy_width(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn data_width(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_data_width(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn prefix_len(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_prefix_len(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn suffix_len(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_suffix_len(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn dummy_len(self) -> u32 { get(self.0, 16, 3) }
    pub const fn set_dummy_len(&mut self, value: u32) { set(&mut self.0, 16, 3, value) }
    pub const fn dtr(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_dtr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MRcmd(pub u32);

impl MRcmd {
    pub const fn prefix(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_prefix(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn suffix(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_suffix(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MWfmt(pub u32);

impl MWfmt {
    pub const fn prefix_width(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_prefix_width(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn addr_width(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_addr_width(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn suffix_width(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_suffix_width(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn dummy_width(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_dummy_width(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn data_width(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_data_width(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn prefix_len(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_prefix_len(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn suffix_len(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_suffix_len(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn dummy_len(self) -> u32 { get(self.0, 16, 3) }
    pub const fn set_dummy_len(&mut self, value: u32) { set(&mut self.0, 16, 3, value) }
    pub const fn dtr(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_dtr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MWcmd(pub u32);

impl MWcmd {
    pub const fn prefix(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_prefix(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn suffix(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_suffix(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Atrans(pub u32);

impl Atrans {
    pub const fn base(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_base(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn size(self) -> u32 { get(self.0, 16, 11) }
    pub const fn set_size(&mut self, value: u32) { set(&mut self.0, 16, 11, value) }
}

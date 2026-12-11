/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2040.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Dma {
    address: usize,
}

impl Dma {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn ch_read_addr(self, n: usize) -> Reg<u32, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x0 + n * 0x40) } }
    pub const fn ch_write_addr(self, n: usize) -> Reg<u32, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x4 + n * 0x40) } }
    pub const fn ch_trans_count(self, n: usize) -> Reg<u32, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x8 + n * 0x40) } }
    pub const fn ch_ctrl_trig(self, n: usize) -> Reg<ChCtrlTrig, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0xc + n * 0x40) } }
    pub const fn ch_al1_ctrl(self, n: usize) -> Reg<u32, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x10 + n * 0x40) } }
    pub const fn ch_al1_read_addr(self, n: usize) -> Reg<u32, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x14 + n * 0x40) } }
    pub const fn ch_al1_write_addr(self, n: usize) -> Reg<u32, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x18 + n * 0x40) } }
    pub const fn ch_al1_trans_count_trig(self, n: usize) -> Reg<u32, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x1c + n * 0x40) } }
    pub const fn ch_al2_ctrl(self, n: usize) -> Reg<u32, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x20 + n * 0x40) } }
    pub const fn ch_al2_trans_count(self, n: usize) -> Reg<u32, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x24 + n * 0x40) } }
    pub const fn ch_al2_read_addr(self, n: usize) -> Reg<u32, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x28 + n * 0x40) } }
    pub const fn ch_al2_write_addr_trig(self, n: usize) -> Reg<u32, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x2c + n * 0x40) } }
    pub const fn ch_al3_ctrl(self, n: usize) -> Reg<u32, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x30 + n * 0x40) } }
    pub const fn ch_al3_write_addr(self, n: usize) -> Reg<u32, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x34 + n * 0x40) } }
    pub const fn ch_al3_trans_count(self, n: usize) -> Reg<u32, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x38 + n * 0x40) } }
    pub const fn ch_al3_read_addr_trig(self, n: usize) -> Reg<u32, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x3c + n * 0x40) } }
    pub const fn intr(self) -> Reg<Intr, RW> { unsafe { Reg::new(self.address + 0x400) } }
    pub const fn inte(self, n: usize) -> Reg<Inte, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x404 + n * 0x10) } }
    pub const fn intf(self, n: usize) -> Reg<Intf, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x408 + n * 0x10) } }
    pub const fn ints(self, n: usize) -> Reg<Ints, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x40c + n * 0x10) } }
    pub const fn timer(self, n: usize) -> Reg<Timer, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x420 + n * 0x4) } }
    pub const fn multi_chan_trigger(self) -> Reg<MultiChanTrigger, RW> { unsafe { Reg::new(self.address + 0x430) } }
    pub const fn sniff_ctrl(self) -> Reg<SniffCtrl, RW> { unsafe { Reg::new(self.address + 0x434) } }
    pub const fn sniff_data(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x438) } }
    pub const fn fifo_levels(self) -> Reg<FifoLevels, R> { unsafe { Reg::new(self.address + 0x440) } }
    pub const fn chan_abort(self) -> Reg<ChanAbort, RW> { unsafe { Reg::new(self.address + 0x444) } }
    pub const fn n_channels(self) -> Reg<NChannels, R> { unsafe { Reg::new(self.address + 0x448) } }
    pub const fn ch_dbg_ctdreq(self, n: usize) -> Reg<ChDbgCtdreq, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x800 + n * 0x40) } }
    pub const fn ch_dbg_tcr(self, n: usize) -> Reg<u32, R> { assert!(n < 12); unsafe { Reg::new(self.address + 0x804 + n * 0x40) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChCtrlTrig(pub u32);

impl ChCtrlTrig {
    pub const fn en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn high_priority(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_high_priority(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn data_size(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_data_size(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn incr_read(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_incr_read(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn incr_write(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_incr_write(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ring_size(self) -> u32 { get(self.0, 6, 4) }
    pub const fn set_ring_size(&mut self, value: u32) { set(&mut self.0, 6, 4, value) }
    pub const fn ring_sel(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ring_sel(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn chain_to(self) -> u32 { get(self.0, 11, 4) }
    pub const fn set_chain_to(&mut self, value: u32) { set(&mut self.0, 11, 4, value) }
    pub const fn treq_sel(self) -> u32 { get(self.0, 15, 6) }
    pub const fn set_treq_sel(&mut self, value: u32) { set(&mut self.0, 15, 6, value) }
    pub const fn irq_quiet(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_irq_quiet(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn bswap(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_bswap(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn sniff_en(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_sniff_en(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn busy(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn write_error(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_write_error(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn read_error(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_read_error(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ahb_error(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr(pub u32);

impl Intr {
    pub const fn intr(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_intr(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Inte(pub u32);

impl Inte {
    pub const fn inte(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_inte(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intf(pub u32);

impl Intf {
    pub const fn intf(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_intf(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ints(pub u32);

impl Ints {
    pub const fn ints(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_ints(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Timer(pub u32);

impl Timer {
    pub const fn y(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_y(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn x(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_x(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MultiChanTrigger(pub u32);

impl MultiChanTrigger {
    pub const fn multi_chan_trigger(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_multi_chan_trigger(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SniffCtrl(pub u32);

impl SniffCtrl {
    pub const fn en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn dmach(self) -> u32 { get(self.0, 1, 4) }
    pub const fn set_dmach(&mut self, value: u32) { set(&mut self.0, 1, 4, value) }
    pub const fn calc(self) -> u32 { get(self.0, 5, 4) }
    pub const fn set_calc(&mut self, value: u32) { set(&mut self.0, 5, 4, value) }
    pub const fn bswap(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_bswap(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn out_rev(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_out_rev(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn out_inv(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_out_inv(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FifoLevels(pub u32);

impl FifoLevels {
    pub const fn tdf_lvl(self) -> u32 { get(self.0, 0, 8) }
    pub const fn waf_lvl(self) -> u32 { get(self.0, 8, 8) }
    pub const fn raf_lvl(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChanAbort(pub u32);

impl ChanAbort {
    pub const fn chan_abort(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_chan_abort(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct NChannels(pub u32);

impl NChannels {
    pub const fn n_channels(self) -> u32 { get(self.0, 0, 5) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChDbgCtdreq(pub u32);

impl ChDbgCtdreq {
    pub const fn ch_dbg_ctdreq(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_ch_dbg_ctdreq(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

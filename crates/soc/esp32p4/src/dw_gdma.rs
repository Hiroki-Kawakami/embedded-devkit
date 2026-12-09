/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A channel of the DW_GDMA that copies one block from memory to a peripheral
 * with a hardware handshake, from a linked list item in internal memory.
 */

use core::cell::UnsafeCell;

use devkit_core::cache;

use crate::regs::dw_gdma::{ChCfg1, ChCtl0, ChCtl1, ChLlp0};
use crate::regs::{DW_GDMA, HP_SYS_CLKRST};

/// Of the registers, from 1.
const CHANNEL: usize = 1;
const LIST: u32 = 3;
const MEMORY_TO_PERIPHERAL: u32 = 1;
const PORT_PERIPHERAL: bool = false;
const PORT_MEMORY: bool = true;
const WIDTH_64: u32 = 3;
const BURST_256: u32 = 7;
const BURST_512: u32 = 8;
const AXI_BURST: u32 = 16;
const TRANSFER_DONE: u32 = 1 << 1;
const ALL_EVENTS: u32 = u32::MAX;
const NON_CACHEABLE: usize = 0x4000_0000;

#[repr(C, align(64))]
struct Item(UnsafeCell<[u32; 16]>);

unsafe impl Sync for Item {}

/// Only written while the channel does not read it.
static ITEM: Item = Item(UnsafeCell::new([0; 16]));

/// What a transfer is, besides where it reads from.
#[derive(Clone, Copy)]
pub(crate) struct Transfer {
    pub destination: usize,
    /// The peripheral's number for handshakes.
    pub handshake: u32,
    /// In bytes, a multiple of 8.
    pub len: usize,
}

pub(crate) fn init() {
    HP_SYS_CLKRST.soc_clk_ctrl0().modify(|w| w.set_reg_gdma_cpu_clk_en(true));
    HP_SYS_CLKRST.soc_clk_ctrl1().modify(|w| w.set_reg_gdma_sys_clk_en(true));
    HP_SYS_CLKRST.hp_rst_en0().modify(|w| w.set_reg_rst_en_gdma(true));
    HP_SYS_CLKRST.hp_rst_en0().modify(|w| w.set_reg_rst_en_gdma(false));
    DW_GDMA.reset0().write(|w| w.set_dmac_rst(true));
    while DW_GDMA.reset0().read().dmac_rst() {}
    DW_GDMA.cfg0().write(|w| {
        w.set_dmac_en(true);
        w.set_int_en(true);
    });
}

pub(crate) fn deinit() {
    abort();
    DW_GDMA.cfg0().write(|w| w.set_dmac_en(false));
    HP_SYS_CLKRST.soc_clk_ctrl1().modify(|w| w.set_reg_gdma_sys_clk_en(false));
    HP_SYS_CLKRST.soc_clk_ctrl0().modify(|w| w.set_reg_gdma_cpu_clk_en(false));
}

/// Sets up the channel for `transfer`, with an interrupt at its end.
pub(crate) fn configure(transfer: &Transfer) {
    let item = ITEM.0.get().cast::<u8>();
    cache::writeback(item, size_of::<Item>());
    unsafe { cache::invalidate(item, size_of::<Item>()) };
    DW_GDMA.ch_cfg0(CHANNEL).write(|w| {
        w.set_ch_src_multblk_type(LIST);
        w.set_ch_dst_multblk_type(LIST);
    });
    DW_GDMA.ch_cfg1(CHANNEL).write_value({
        let mut cfg = ChCfg1(0);
        cfg.set_ch_tt_fc(MEMORY_TO_PERIPHERAL);
        cfg.set_ch_hs_sel_src(false);
        cfg.set_ch_hs_sel_dst(false);
        cfg.set_ch_dst_per(transfer.handshake);
        cfg.set_ch_ch_prior(1);
        cfg.set_ch_src_osr_lmt(5 - 1);
        cfg.set_ch_dst_osr_lmt(2 - 1);
        cfg
    });
    DW_GDMA.ch_intstatus_enable0(CHANNEL).write(|w| w.0 = ALL_EVENTS);
    DW_GDMA.ch_intclear0(CHANNEL).write(|w| w.0 = ALL_EVENTS);
    DW_GDMA.ch_intsignal_enable0(CHANNEL).write(|w| w.0 = TRANSFER_DONE);
}

/// Starts a transfer from `source`. The channel has to be idle.
pub(crate) fn start(transfer: &Transfer, source: usize) {
    let mut ctl0 = ChCtl0(0);
    ctl0.set_ch_sms(PORT_MEMORY);
    ctl0.set_ch_dms(PORT_PERIPHERAL);
    ctl0.set_ch_sinc(false);
    ctl0.set_ch_dinc(true);
    ctl0.set_ch_src_tr_width(WIDTH_64);
    ctl0.set_ch_dst_tr_width(WIDTH_64);
    ctl0.set_ch_src_msize(BURST_512);
    ctl0.set_ch_dst_msize(BURST_256);
    let mut ctl1 = ChCtl1(0);
    ctl1.set_ch_arlen_en(true);
    ctl1.set_ch_arlen(AXI_BURST);
    ctl1.set_ch_awlen_en(true);
    ctl1.set_ch_awlen(AXI_BURST);
    ctl1.set_ch_shadowreg_or_lli_last(true);
    ctl1.set_ch_shadowreg_or_lli_valid(true);
    let item = ITEM.0.get();
    let uncached = (item.addr() + NON_CACHEABLE) as *mut u32;
    let mut words = [0u32; 16];
    words[0] = source as u32;
    words[2] = transfer.destination as u32;
    words[4] = (transfer.len / 8 - 1) as u32;
    words[8] = ctl0.0;
    words[9] = ctl1.0;
    for (i, word) in words.into_iter().enumerate() {
        unsafe { uncached.add(i).write_volatile(word) };
    }
    let mut llp = ChLlp0(0);
    llp.set_ch_lms(PORT_MEMORY);
    llp.set_ch_loc0((item.addr() >> 6) as u32);
    DW_GDMA.ch_llp0(CHANNEL).write_value(llp);
    DW_GDMA.ch_llp1(CHANNEL).write(|w| w.0 = 0);
    DW_GDMA.chen0().write(|w| w.0 = 0x101 << (CHANNEL - 1));
}

/// Clears the events of the channel, and returns whether its transfer ended.
pub(crate) fn take_done() -> bool {
    let status = DW_GDMA.ch_intstatus0(CHANNEL).read().0;
    DW_GDMA.ch_intclear0(CHANNEL).write(|w| w.0 = status);
    status & TRANSFER_DONE != 0
}

pub(crate) fn abort() {
    DW_GDMA.ch_intsignal_enable0(CHANNEL).write(|w| w.0 = 0);
    let bit = 0x101 << (CHANNEL - 1);
    if DW_GDMA.chen0().read().0 & 1 << (CHANNEL - 1) != 0 {
        DW_GDMA.chen1().write(|w| w.0 = bit);
        while DW_GDMA.chen1().read().0 & bit != 0 {}
    }
    DW_GDMA.ch_intclear0(CHANNEL).write(|w| w.0 = ALL_EVENTS);
}

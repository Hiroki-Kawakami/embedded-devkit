/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The DW_GDMA, a DW_axi_dmac: a channel that copies one block from memory to
 * a peripheral, from a linked list item in internal memory.
 */

use core::cell::UnsafeCell;

use devkit_core::cache;
pub(crate) use driver_synopsys::dw_axi_dmac::Transfer;
use driver_synopsys::dw_axi_dmac::{Dmac, ITEM_WORDS};

use crate::regs::HP_SYS_CLKRST;

const DMAC: Dmac = unsafe { Dmac::new(0x5008_1000) };
const CHANNEL: usize = 1;
const NON_CACHEABLE: usize = 0x4000_0000;

#[repr(C, align(64))]
struct Item(UnsafeCell<[u32; ITEM_WORDS]>);

unsafe impl Sync for Item {}

/// Only written while the channel does not read it.
static ITEM: Item = Item(UnsafeCell::new([0; ITEM_WORDS]));

pub(crate) fn init() {
    HP_SYS_CLKRST.soc_clk_ctrl0().modify(|w| w.set_reg_gdma_cpu_clk_en(true));
    HP_SYS_CLKRST.soc_clk_ctrl1().modify(|w| w.set_reg_gdma_sys_clk_en(true));
    HP_SYS_CLKRST.hp_rst_en0().modify(|w| w.set_reg_rst_en_gdma(true));
    HP_SYS_CLKRST.hp_rst_en0().modify(|w| w.set_reg_rst_en_gdma(false));
    DMAC.enable();
}

pub(crate) fn deinit() {
    abort();
    DMAC.disable();
    HP_SYS_CLKRST.soc_clk_ctrl1().modify(|w| w.set_reg_gdma_sys_clk_en(false));
    HP_SYS_CLKRST.soc_clk_ctrl0().modify(|w| w.set_reg_gdma_cpu_clk_en(false));
}

/// Sets up the channel for `transfer`, with an interrupt at its end.
pub(crate) fn configure(transfer: &Transfer) {
    let item = ITEM.0.get().cast::<u8>();
    cache::writeback(item, size_of::<Item>());
    unsafe { cache::invalidate(item, size_of::<Item>()) };
    DMAC.configure(CHANNEL, transfer);
}

/// Starts a transfer from `source`. The channel has to be idle.
pub(crate) fn start(transfer: &Transfer, source: usize) {
    let item = ITEM.0.get().addr();
    let uncached = (item + NON_CACHEABLE) as *mut u32;
    unsafe { DMAC.start(CHANNEL, transfer, source, uncached, item) };
}

/// Clears the events of the channel, and returns whether its transfer ended.
pub(crate) fn take_done() -> bool {
    DMAC.take_done(CHANNEL)
}

pub(crate) fn abort() {
    DMAC.abort(CHANNEL);
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A channel of the DW_axi_dmac that copies one block from memory to a
 * peripheral with a hardware handshake, from a linked list item.
 */

pub mod regs;

use regs::{ChCfg1, ChCtl0, ChCtl1, ChLlp0};

/// The words of a linked list item, which starts at a multiple of 64 bytes.
pub const ITEM_WORDS: usize = 16;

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

/// What a transfer is, besides where it reads from.
#[derive(Clone, Copy)]
pub struct Transfer {
    pub destination: usize,
    /// The peripheral's number for handshakes.
    pub handshake: u32,
    /// In bytes, a multiple of 8.
    pub len: usize,
}

/// The DMAC's registers, which its owner has. Channels are numbered from 1.
#[derive(Clone, Copy)]
pub struct Dmac {
    regs: regs::Dmac,
}

impl Dmac {
    /// # Safety
    /// `address` must be that of a DW_axi_dmac.
    pub const unsafe fn new(address: usize) -> Self {
        Self { regs: unsafe { regs::Dmac::new(address) } }
    }

    /// Resets and enables it, once the SoC has clocked it.
    pub fn enable(self) {
        self.regs.reset0().write(|w| w.set_dmac_rst(true));
        while self.regs.reset0().read().dmac_rst() {}
        self.regs.cfg0().write(|w| {
            w.set_dmac_en(true);
            w.set_int_en(true);
        });
    }

    pub fn disable(self) {
        self.regs.cfg0().write(|w| w.set_dmac_en(false));
    }

    /// Sets up `channel` for `transfer`, with an interrupt at its end.
    pub fn configure(self, channel: usize, transfer: &Transfer) {
        let regs = self.regs;
        regs.ch_cfg0(channel).write(|w| {
            w.set_ch_src_multblk_type(LIST);
            w.set_ch_dst_multblk_type(LIST);
        });
        regs.ch_cfg1(channel).write_value({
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
        regs.ch_intstatus_enable0(channel).write(|w| w.0 = ALL_EVENTS);
        regs.ch_intclear0(channel).write(|w| w.0 = ALL_EVENTS);
        regs.ch_intsignal_enable0(channel).write(|w| w.0 = TRANSFER_DONE);
    }

    /// Starts `transfer` from `source` on `channel`, which has to be idle,
    /// with the item at `item_address` for the DMAC, which `item` writes
    /// without the caches.
    ///
    /// # Safety
    /// `item` must be valid for writes of `ITEM_WORDS` words, and the DMAC
    /// must not read the item meanwhile.
    pub unsafe fn start(self, channel: usize, transfer: &Transfer, source: usize, item: *mut u32, item_address: usize) {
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
        let mut words = [0u32; ITEM_WORDS];
        words[0] = source as u32;
        words[2] = transfer.destination as u32;
        words[4] = (transfer.len / 8 - 1) as u32;
        words[8] = ctl0.0;
        words[9] = ctl1.0;
        for (i, word) in words.into_iter().enumerate() {
            unsafe { item.add(i).write_volatile(word) };
        }
        let mut llp = ChLlp0(0);
        llp.set_ch_lms(PORT_MEMORY);
        llp.set_ch_loc0((item_address >> 6) as u32);
        self.regs.ch_llp0(channel).write_value(llp);
        self.regs.ch_llp1(channel).write(|w| w.0 = 0);
        self.regs.chen0().write(|w| w.0 = 0x101 << (channel - 1));
    }

    /// Clears the events of `channel`, and returns whether its transfer ended.
    pub fn take_done(self, channel: usize) -> bool {
        let status = self.regs.ch_intstatus0(channel).read().0;
        self.regs.ch_intclear0(channel).write(|w| w.0 = status);
        status & TRANSFER_DONE != 0
    }

    /// Stops `channel`, and turns its interrupt off.
    pub fn abort(self, channel: usize) {
        let regs = self.regs;
        regs.ch_intsignal_enable0(channel).write(|w| w.0 = 0);
        let bit = 0x101 << (channel - 1);
        if regs.chen0().read().0 & 1 << (channel - 1) != 0 {
            regs.chen1().write(|w| w.0 = bit);
            while regs.chen1().read().0 & bit != 0 {}
        }
        regs.ch_intclear0(channel).write(|w| w.0 = ALL_EVENTS);
    }
}

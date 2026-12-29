/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The AHB GDMA: channels that play a ring of the HAL to a peripheral, from
 * descriptors in internal memory that lead back to the first one.
 */

use alloc::sync::Arc;
use core::cell::UnsafeCell;

use devkit::cache;
use devkit::claim::{Claim, Claims};
use devkit::hal::i2s::Ring;
use devkit::hal::{self, Error};
use devkit::sync::{OnceLock, Spinlock};

use crate::interrupt::{Interrupt, Source};
use crate::regs::{AHB_DMA, HP_SYS_CLKRST};

const CHANNELS: usize = 3;
const SOURCES: [Source; CHANNELS] = [Source::AhbPdmaOutCh0, Source::AhbPdmaOutCh1, Source::AhbPdmaOutCh2];
const DESCRIPTOR_COUNT: usize = 16;
const DESCRIPTOR_WORDS: usize = 3;
/// The most that a descriptor can have in whole words.
const DESCRIPTOR_MAX: usize = 4092;
const LENGTH_SHIFT: u32 = 12;
const EOF: u32 = 1 << 30;
const OWNED_BY_DMA: u32 = 1 << 31;
const NON_CACHEABLE: usize = 0x4000_0000;
/// What the channels may read: the flash, the PSRAM and L2MEM.
const MEMORY_START: u32 = 0x4000_0000;
const MEMORY_END: u32 = 0x4ffc_0000;

#[repr(C, align(64))]
struct Table(UnsafeCell<[[u32; DESCRIPTOR_WORDS]; DESCRIPTOR_COUNT]>);

unsafe impl Sync for Table {}

/// Each only written while its channel does not read it, under the claim.
static TABLES: [Table; CHANNELS] = [const { Table(UnsafeCell::new([[0; DESCRIPTOR_WORDS]; DESCRIPTOR_COUNT])) }; CHANNELS];

struct Playing {
    ring: Arc<Ring>,
    descriptors_per_block: usize,
}

static PLAYING: [Spinlock<Option<Playing>>; CHANNELS] = [const { Spinlock::new(None) }; CHANNELS];
static CLAIMS: Claims = Claims::new();
static CLOCKS: OnceLock<()> = OnceLock::new();

/// A channel that reads memory.
pub(crate) struct Output {
    channel: usize,
    interrupt: Interrupt,
    _claim: Claim,
}

impl Output {
    /// For the peripheral of this number.
    pub(crate) fn new(peripheral: u32) -> hal::Result<Self> {
        let (channel, claim) = (0..CHANNELS)
            .find_map(|channel| CLAIMS.claim(channel).ok().map(|claim| (channel, claim)))
            .ok_or(Error::InUse)?;
        CLOCKS.get_or_init(|| {
            HP_SYS_CLKRST.soc_clk_ctrl1().modify(|w| w.set_reg_ahb_pdma_sys_clk_en(true));
            HP_SYS_CLKRST.hp_rst_en1().modify(|w| w.set_reg_rst_en_ahb_pdma(true));
            HP_SYS_CLKRST.hp_rst_en1().modify(|w| w.set_reg_rst_en_ahb_pdma(false));
            AHB_DMA.misc_conf().modify(|w| w.set_clk_en(true));
            AHB_DMA.misc_conf().modify(|w| w.set_ahbm_rst_inter(true));
            AHB_DMA.misc_conf().modify(|w| w.set_ahbm_rst_inter(false));
            AHB_DMA.intr_mem_start_addr().write(|w| w.set_access_intr_mem_start_addr(MEMORY_START));
            AHB_DMA.intr_mem_end_addr().write(|w| w.set_access_intr_mem_end_addr(MEMORY_END));
        });
        let arg = core::ptr::without_provenance_mut(channel);
        let interrupt = unsafe { Interrupt::new(SOURCES[channel], None, handler, arg) }?;
        AHB_DMA.out_peri_sel_ch(channel).write(|w| w.set_peri_out_sel_ch(peripheral));
        interrupt.enable();
        Ok(Self { channel, interrupt, _claim: claim })
    }

    /// Stops what it plays, and drops what it has read ahead.
    pub(crate) fn reset(&mut self) {
        AHB_DMA.out_int_ena_ch(self.channel).write(|_| {});
        AHB_DMA.out_link_ch(self.channel).modify(|w| w.set_outlink_stop_ch(true));
        AHB_DMA.out_conf0_ch(self.channel).modify(|w| w.set_out_rst_ch(true));
        AHB_DMA.out_conf0_ch(self.channel).modify(|w| w.set_out_rst_ch(false));
        // Dropped outside the critical section.
        let _playing = PLAYING[self.channel].with(Option::take);
    }

    /// Plays `ring` until `reset`, which has to come before it as well.
    /// `Unsupported` for more than 16 blocks of 4 KB, or as many longer ones.
    pub(crate) fn start(&mut self, ring: Arc<Ring>) -> hal::Result<()> {
        let channel = self.channel;
        let descriptors_per_block = ring.block_bytes().div_ceil(DESCRIPTOR_MAX);
        let count = ring.blocks() * descriptors_per_block;
        if count > DESCRIPTOR_COUNT {
            return Err(Error::Unsupported);
        }
        let table = TABLES[channel].0.get();
        cache::writeback(table.cast(), size_of::<Table>());
        unsafe { cache::invalidate(table.cast(), size_of::<Table>()) };
        let descriptors = table.cast::<[u32; DESCRIPTOR_WORDS]>();
        for n in 0..count {
            let (block, part) = (n / descriptors_per_block, n % descriptors_per_block);
            let len = (ring.block_bytes() - part * DESCRIPTOR_MAX).min(DESCRIPTOR_MAX);
            let eof = if part + 1 == descriptors_per_block { EOF } else { 0 };
            let descriptor = [
                len as u32 | (len as u32) << LENGTH_SHIFT | eof | OWNED_BY_DMA,
                (ring.address() + block * ring.block_bytes() + part * DESCRIPTOR_MAX) as u32,
                descriptors.wrapping_add((n + 1) % count).addr() as u32,
            ];
            let uncached = descriptors.wrapping_add(n).wrapping_byte_add(NON_CACHEABLE);
            unsafe { uncached.write_volatile(descriptor) };
        }
        PLAYING[channel].with(|playing| *playing = Some(Playing { ring, descriptors_per_block }));

        AHB_DMA.out_conf0_ch(channel).modify(|w| {
            w.set_out_auto_wrback_ch(false);
            w.set_out_eof_mode_ch(true);
            w.set_outdscr_burst_en_ch(true);
            w.set_out_data_burst_en_ch(true);
        });
        AHB_DMA.out_conf1_ch(channel).modify(|w| w.set_out_check_owner_ch(false));
        AHB_DMA.out_int_clr_ch(channel).write(|w| w.0 = u32::MAX);
        AHB_DMA.out_int_ena_ch(channel).write(|w| w.set_out_eof_ch_int_ena(true));
        AHB_DMA.out_link_addr_ch(channel).write(|w| w.set_outlink_addr_ch(descriptors.addr() as u32));
        AHB_DMA.out_link_ch(channel).modify(|w| w.set_outlink_start_ch(true));
        Ok(())
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        self.interrupt.disable();
        self.reset();
    }
}

unsafe fn handler(arg: *mut ()) {
    let channel = arg.addr();
    AHB_DMA.out_int_clr_ch(channel).write(|w| w.set_out_eof_ch_int_clr(true));
    let last = AHB_DMA.out_eof_des_addr_ch(channel).read().0 as usize;
    let playing = PLAYING[channel]
        .with(|playing| playing.as_ref().map(|playing| (playing.ring.clone(), playing.descriptors_per_block)));
    if let Some((ring, descriptors_per_block)) = playing {
        let index = last.wrapping_sub(TABLES[channel].0.get().addr()) / size_of::<[u32; DESCRIPTOR_WORDS]>();
        let block = index / descriptors_per_block;
        if block < ring.blocks() {
            ring.played(block);
        }
    }
}

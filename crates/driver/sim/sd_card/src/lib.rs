/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The slot for SD cards of the simulator, as a block device.
 */

#![no_std]

use core::ptr::null_mut;
use core::sync::atomic::{AtomicU32, Ordering};

use devkit::device::block::{Driver, Info, Kind, MediaInfo, Medium};
use devkit::device::{Error, Result};
use devkit::reg::{R, RW, Reg, W};
use devkit::sync::Signal;
use devkit::{IoSlice, IoSliceMut, hal, info};
use soc::interrupt::Interrupt;

#[allow(dead_code)]
mod protocol;

const fn reg<A>(offset: usize) -> Reg<u32, A> {
    unsafe { Reg::new(protocol::ADDRESS + offset) }
}

const ENABLE: Reg<u32, W> = reg(protocol::ENABLE);
const EVENTS: Reg<u32, RW> = reg(protocol::EVENTS);
const CARD: Reg<u32, R> = reg(protocol::CARD);
const BLOCKS_LOW: Reg<u32, R> = reg(protocol::BLOCKS_LOW);
const BLOCKS_HIGH: Reg<u32, R> = reg(protocol::BLOCKS_HIGH);
const READ_ONLY: Reg<u32, R> = reg(protocol::READ_ONLY);
const TRANSFER_CARD: Reg<u32, W> = reg(protocol::TRANSFER_CARD);
const TRANSFER_BLOCK_LOW: Reg<u32, W> = reg(protocol::TRANSFER_BLOCK_LOW);
const TRANSFER_BLOCK_HIGH: Reg<u32, W> = reg(protocol::TRANSFER_BLOCK_HIGH);
const TRANSFER_COUNT: Reg<u32, W> = reg(protocol::TRANSFER_COUNT);
const TRANSFER_ADDRESS: Reg<u32, W> = reg(protocol::TRANSFER_ADDRESS);
const COMMAND: Reg<u32, W> = reg(protocol::COMMAND);
const CANCEL: Reg<u32, W> = reg(protocol::CANCEL);
const STATUS: Reg<u32, R> = reg(protocol::STATUS);

static DONE: Signal<()> = Signal::new();
static CARD_CHANGED: Signal<()> = Signal::new();

pub struct SimSdCard {
    info: Info,
    /// The number of the card that the medium is told of.
    card: AtomicU32,
    _interrupt: Interrupt,
}

impl SimSdCard {
    /// `InUse` if there is one already.
    pub fn new() -> hal::Result<Self> {
        let interrupt = unsafe { Interrupt::new(protocol::INTERRUPT, None, something_happened, null_mut()) }?;
        ENABLE.write_value(1);
        interrupt.enable();
        let info = Info { kind: Kind::SdCard, removable: true };
        Ok(Self { info, card: AtomicU32::new(0), _interrupt: interrupt })
    }

    /// `count` blocks at `address`, which stay there until this is dropped.
    async fn transfer(&self, command: u32, block: u64, address: usize, count: usize) -> Result<()> {
        struct Transfer;

        impl Drop for Transfer {
            fn drop(&mut self) {
                CANCEL.write_value(1);
            }
        }

        DONE.try_take();
        TRANSFER_CARD.write_value(self.card.load(Ordering::Relaxed));
        TRANSFER_BLOCK_LOW.write_value(block as u32);
        TRANSFER_BLOCK_HIGH.write_value((block >> 32) as u32);
        TRANSFER_COUNT.write_value(count as u32);
        TRANSFER_ADDRESS.write_value(address as u32);
        let _transfer = Transfer;
        COMMAND.write_value(command);
        loop {
            match STATUS.read() {
                protocol::STATUS_OK => return Ok(()),
                protocol::STATUS_RUNNING => DONE.wait_async().await,
                protocol::STATUS_REMOVED => return Err(Error::Removed),
                _ => return Err(Error::Hardware(hal::Error::Bus)),
            }
        }
    }
}

/// The number of the card in the slot, with what it is.
fn card() -> Option<(u32, MediaInfo)> {
    loop {
        let card = CARD.read();
        let blocks = u64::from(BLOCKS_HIGH.read()) << 32 | u64::from(BLOCKS_LOW.read());
        let info = MediaInfo { block_size: protocol::BLOCK, blocks, read_only: READ_ONLY.read() != 0 };
        // Another one may have come in between.
        if CARD.read() == card {
            return (card != 0).then_some((card, info));
        }
    }
}

impl Driver for SimSdCard {
    fn info(&self) -> &Info {
        &self.info
    }

    async fn run(&self, medium: &Medium) {
        loop {
            let Some((card, info)) = card() else {
                CARD_CHANGED.wait_async().await;
                continue;
            };
            self.card.store(card, Ordering::Relaxed);
            info!("SD card: {} blocks{}", info.blocks, if info.read_only { ", read-only" } else { "" });
            medium.inserted(info);
            while CARD.read() == card {
                CARD_CHANGED.wait_async().await;
            }
            info!("SD card: removed");
            medium.removed().await;
        }
    }

    async fn read(&self, lba: u64, mut out: IoSliceMut<'_>) -> Result<()> {
        let (address, count) = (out.as_mut_ptr().addr(), out.len() / protocol::BLOCK);
        self.transfer(protocol::COMMAND_READ, lba, address, count).await
    }

    async fn write(&self, lba: u64, data: IoSlice<'_>) -> Result<()> {
        self.transfer(protocol::COMMAND_WRITE, lba, data.as_ptr().addr(), data.len() / protocol::BLOCK).await
    }
}

unsafe fn something_happened(_: *mut ()) {
    let events = EVENTS.read();
    EVENTS.write_value(events);
    if events & protocol::EVENT_DONE != 0 {
        DONE.signal(());
    }
    if events & protocol::EVENT_CARD != 0 {
        CARD_CHANGED.signal(());
    }
}

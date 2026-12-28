/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The protocol of SD memory cards, by the SD Physical Layer Specification.
 */

use alloc::sync::Arc;

use devkit::device::block::MediaInfo;
use devkit::executor::sleep;
use devkit::hal::sdmmc::{Bytes, Command, Config, Data, Host, Response, SharedHost, Width};
use devkit::hal::{Error, Result};
use devkit::time::{Duration, Instant};
use devkit::{IoBuffer, IoSlice, IoSliceMut, info, warn};

pub const BLOCK: usize = 512;

pub const GO_IDLE_STATE: u8 = 0;
pub const ALL_SEND_CID: u8 = 2;
pub const SEND_RELATIVE_ADDR: u8 = 3;
pub const SET_BUS_WIDTH: u8 = 6;
pub const SWITCH_FUNC: u8 = 6;
pub const SELECT_CARD: u8 = 7;
pub const SEND_IF_COND: u8 = 8;
pub const SEND_CSD: u8 = 9;
pub const STOP_TRANSMISSION: u8 = 12;
pub const SEND_STATUS: u8 = 13;
pub const SET_BLOCKLEN: u8 = 16;
pub const READ_SINGLE_BLOCK: u8 = 17;
pub const READ_MULTIPLE_BLOCK: u8 = 18;
pub const WRITE_BLOCK: u8 = 24;
pub const WRITE_MULTIPLE_BLOCK: u8 = 25;
pub const SD_SEND_OP_COND: u8 = 41;
pub const SEND_SCR: u8 = 51;
pub const APP_CMD: u8 = 55;

pub const IF_COND: u32 = 0x1aa;
const OCR_VOLTAGES: u32 = 0x00ff_8000;
pub const OCR_READY: u32 = 1 << 31;
pub const OCR_HIGH_CAPACITY: u32 = 1 << 30;
const OCR_MAX_PERFORMANCE: u32 = 1 << 28;

pub const R1_OUT_OF_RANGE: u32 = 1 << 31;
const R1_ERRORS: u32 = 0xfdf9_0000;
pub const R1_READY_FOR_DATA: u32 = 1 << 8;
const R1_STATE: u32 = 0xf << 9;
pub const R1_TRANSFER: u32 = 4 << 9;

const SCR_FOUR_BITS: u8 = 1 << 2;
const SWITCH_CHECK: u32 = 0x00ff_fff1;
pub const SWITCH_SET: u32 = 0x80ff_fff1;

const PROBE_HZ: u32 = 400_000;
const DEFAULT_SPEED_HZ: u32 = 25_000_000;
const HIGH_SPEED_HZ: u32 = 50_000_000;
const READY_TIMEOUT: Duration = Duration::from_secs(1);
const READY_POLL: Duration = Duration::from_millis(10);
const BUSY_TIMEOUT: Duration = Duration::from_secs(1);
const BUSY_POLL: Duration = Duration::from_micros(300);
const ATTEMPTS: usize = 3;

/// A card that is ready for data.
pub struct Card<H> {
    host: Arc<SharedHost<H>>,
    config: Config,
    rca: u32,
    /// Addresses are of blocks, not bytes.
    by_block: bool,
    media: MediaInfo,
    /// It may still be in the data of a command that failed or was dropped.
    unsettled: bool,
}

impl<H: Host> Card<H> {
    /// `None` if there is no card.
    pub async fn init(host: &Arc<SharedHost<H>>, config: &Config) -> Result<Option<Self>> {
        let probe = Config { slot: config.slot, width: Width::One, frequency_hz: PROBE_HZ };
        let media = MediaInfo { block_size: BLOCK, blocks: 0, read_only: false };
        let mut card = Self { host: host.clone(), config: probe, rca: 0, by_block: false, media, unsettled: false };
        card.command(GO_IDLE_STATE, 0, Response::None).await?;
        let version2 = match card.command(SEND_IF_COND, IF_COND, Response::R7).await {
            Ok(response) if response & 0xfff == IF_COND => true,
            Ok(_) => return Err(Error::Unsupported),
            Err(Error::Timeout) => false,
            Err(error) => return Err(error),
        };
        let Some(ocr) = card.power_up(version2).await? else { return Ok(None) };
        card.by_block = ocr & OCR_HIGH_CAPACITY != 0;
        card.command(ALL_SEND_CID, 0, Response::R2).await?;
        card.rca = card.command(SEND_RELATIVE_ADDR, 0, Response::R6).await? & 0xffff_0000;
        let csd = card.host.lock().await.command(&card.config, &command(SEND_CSD, card.rca, Response::R2)).await?;
        card.media = media_info(&csd)?;
        check(card.command(SELECT_CARD, card.rca, Response::R1b).await?)?;
        if !card.by_block {
            check(card.command(SET_BLOCKLEN, BLOCK as u32, Response::R1).await?)?;
        }
        card.speed_up(config).await?;
        info!(
            "SD card: {} MB, {} bit at {} MHz{}",
            card.media.blocks / (1_000_000 / BLOCK as u64),
            if card.config.width == Width::Four { 4 } else { 1 },
            card.config.frequency_hz / 1_000_000,
            if card.media.read_only { ", read-only" } else { "" }
        );
        Ok(Some(card))
    }

    pub fn media(&self) -> MediaInfo {
        self.media
    }

    /// The OCR once the card is ready.
    async fn power_up(&mut self, version2: bool) -> Result<Option<u32>> {
        let argument = OCR_VOLTAGES | if version2 { OCR_HIGH_CAPACITY | OCR_MAX_PERFORMANCE } else { 0 };
        let start = Instant::now();
        let mut found = false;
        loop {
            // Unchecked, as this R1 also tells that a card of version 1 did not
            // know the command before.
            match self.command(APP_CMD, 0, Response::R1).await {
                Ok(_) => found = true,
                Err(Error::Timeout) if !found => return Ok(None),
                Err(error) => return Err(error),
            }
            let ocr = self.command(SD_SEND_OP_COND, argument, Response::R3).await?;
            if ocr & OCR_READY != 0 {
                return Ok(Some(ocr));
            }
            if start.elapsed() > READY_TIMEOUT {
                return Err(Error::Timeout);
            }
            sleep(READY_POLL).await;
        }
    }

    /// To the width and the frequency of `config`, as far as the card has them.
    async fn speed_up(&mut self, config: &Config) -> Result<()> {
        let mut buffer = IoBuffer::new(BLOCK).map_err(|_| Error::Unsupported)?;
        self.app_command().await?;
        self.registers(SEND_SCR, 0, buffer.slice_mut(..8)).await?;
        let (spec, widths) = (buffer[0] & 0xf, buffer[1] & 0xf);
        if config.width != Width::One && widths & SCR_FOUR_BITS != 0 {
            self.app_command().await?;
            check(self.command(SET_BUS_WIDTH, 2, Response::R1).await?)?;
            self.config.width = Width::Four;
        }
        self.config.frequency_hz = config.frequency_hz.min(DEFAULT_SPEED_HZ);
        if spec == 0 || config.frequency_hz <= DEFAULT_SPEED_HZ {
            return Ok(());
        }
        self.registers(SWITCH_FUNC, SWITCH_CHECK, buffer.slice_mut(..64)).await?;
        if buffer[13] & 1 << 1 == 0 {
            return Ok(());
        }
        self.registers(SWITCH_FUNC, SWITCH_SET, buffer.slice_mut(..64)).await?;
        if buffer[16] & 0xf != 1 {
            return Ok(());
        }
        self.config.frequency_hz = config.frequency_hz.min(HIGH_SPEED_HZ);
        if let Err(error) = self.transfer(0, Bytes::Read(buffer.slice_mut(..))).await {
            warn!("SD card: {error:?} at {} MHz, slowing down", self.config.frequency_hz / 1_000_000);
            self.config.frequency_hz = DEFAULT_SPEED_HZ;
        }
        Ok(())
    }

    pub async fn read(&mut self, lba: u64, mut out: IoSliceMut<'_>) -> Result<()> {
        let (len, step) = (out.len(), self.step());
        for start in (0..len).step_by(step) {
            let range = start..len.min(start + step);
            let lba = lba + (start / BLOCK) as u64;
            let mut attempts = 1;
            while let Err(error) = self.transfer(lba, Bytes::Read(out.slice_mut(range.clone()))).await {
                if error != Error::Bus || attempts == ATTEMPTS {
                    return Err(error);
                }
                attempts += 1;
            }
        }
        Ok(())
    }

    pub async fn write(&mut self, lba: u64, data: IoSlice<'_>) -> Result<()> {
        let (len, step) = (data.len(), self.step());
        for start in (0..len).step_by(step) {
            let range = start..len.min(start + step);
            let lba = lba + (start / BLOCK) as u64;
            let mut attempts = 1;
            while let Err(error) = self.transfer(lba, Bytes::Write(data.slice(range.clone()))).await {
                if error != Error::Bus || attempts == ATTEMPTS {
                    return Err(error);
                }
                attempts += 1;
            }
        }
        Ok(())
    }

    /// Whether the card still responds.
    pub async fn is_present(&self) -> bool {
        for _ in 0..ATTEMPTS {
            match self.command(SEND_STATUS, self.rca, Response::R1).await {
                Ok(_) => return true,
                Err(Error::Timeout) => {}
                Err(error) => warn!("SD card: its status: {error:?}"),
            }
        }
        false
    }

    fn step(&self) -> usize {
        (self.host.max_len() / BLOCK).max(1) * BLOCK
    }

    /// Up to `step` bytes. The host is locked until the card needs no more of
    /// it, but not while the card programs what was written.
    async fn transfer(&mut self, lba: u64, bytes: Bytes<'_>) -> Result<()> {
        self.settle().await?;
        let several = bytes.len() > BLOCK;
        let write = matches!(bytes, Bytes::Write(_));
        let index = match (write, several) {
            (false, false) => READ_SINGLE_BLOCK,
            (false, true) => READ_MULTIPLE_BLOCK,
            (true, false) => WRITE_BLOCK,
            (true, true) => WRITE_MULTIPLE_BLOCK,
        };
        let address = if self.by_block { lba } else { lba * BLOCK as u64 };
        let address = u32::try_from(address).map_err(|_| Error::InvalidArgument)?;
        self.unsettled = true;
        {
            let mut host = self.host.lock().await;
            let data = Data { bytes, block_size: BLOCK };
            let result = host.transfer(&self.config, &command(index, address, Response::R1), data).await;
            let stopped = if several {
                // Out of range is what the card reads ahead, past its last
                // block.
                let stopped = host.command(&self.config, &command(STOP_TRANSMISSION, 0, Response::R1)).await;
                stopped.and_then(|response| check(response[0] & !R1_OUT_OF_RANGE))
            } else {
                Ok(())
            };
            check(result?[0])?;
            stopped?;
        }
        if write {
            self.wait_ready().await?;
        }
        self.unsettled = false;
        Ok(())
    }

    async fn settle(&mut self) -> Result<()> {
        if !self.unsettled {
            return Ok(());
        }
        // Not responded to unless the card is in data.
        let _ = self.command(STOP_TRANSMISSION, 0, Response::R1).await;
        // Its first status has the errors of what was left.
        let _ = self.command(SEND_STATUS, self.rca, Response::R1).await;
        self.wait_ready().await?;
        self.unsettled = false;
        Ok(())
    }

    /// Until the card has programmed what was written. The host is free in
    /// between.
    async fn wait_ready(&self) -> Result<()> {
        let start = Instant::now();
        loop {
            let status = self.command(SEND_STATUS, self.rca, Response::R1).await?;
            check(status)?;
            if status & R1_READY_FOR_DATA != 0 && status & R1_STATE == R1_TRANSFER {
                return Ok(());
            }
            if start.elapsed() > BUSY_TIMEOUT {
                return Err(Error::Timeout);
            }
            sleep(BUSY_POLL).await;
        }
    }

    async fn registers(&self, index: u8, argument: u32, out: IoSliceMut<'_>) -> Result<()> {
        let data = Data { block_size: out.len(), bytes: Bytes::Read(out) };
        let command = command(index, argument, Response::R1);
        check(self.host.lock().await.transfer(&self.config, &command, data).await?[0])
    }

    async fn app_command(&self) -> Result<()> {
        check(self.command(APP_CMD, self.rca, Response::R1).await?)
    }

    async fn command(&self, index: u8, argument: u32, response: Response) -> Result<u32> {
        Ok(self.host.lock().await.command(&self.config, &command(index, argument, response)).await?[0])
    }
}

fn command(index: u8, argument: u32, response: Response) -> Command {
    Command { index, argument, response }
}

fn check(response: u32) -> Result<()> {
    if response & R1_ERRORS == 0 { Ok(()) } else { Err(Error::Bus) }
}

/// From the CSD, the lowest 32 bits first.
pub fn media_info(csd: &[u32; 4]) -> Result<MediaInfo> {
    let bits = |high: usize, low: usize| {
        let word = u64::from(csd[low / 32]) | u64::from(*csd.get(low / 32 + 1).unwrap_or(&0)) << 32;
        word >> (low % 32) & ((1 << (high - low + 1)) - 1)
    };
    let blocks = match bits(127, 126) {
        0 => {
            let bytes = (bits(73, 62) + 1) << (bits(49, 47) + 2 + bits(83, 80));
            bytes / BLOCK as u64
        }
        1 => (bits(69, 48) + 1) * 1024,
        _ => return Err(Error::Unsupported),
    };
    Ok(MediaInfo { block_size: BLOCK, blocks, read_only: bits(13, 12) != 0 })
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::sync::Arc;

use super::sdmmc::{Buffer, Command, Config, Data, Direction, Host, Response, SharedHost, Slot, Width};
use super::{Error, Result};
use crate::executor::sleep;
use crate::time::Duration;

const IO_SEND_OP_COND: u8 = 5;
const SEND_RELATIVE_ADDR: u8 = 3;
const SELECT_CARD: u8 = 7;
const GO_IDLE_STATE: u8 = 0;
const IO_RW_DIRECT: u8 = 52;
const IO_RW_EXTENDED: u8 = 53;

const CCCR_FN_ENABLE: u32 = 0x02;
const CCCR_FN_READY: u32 = 0x03;
const CCCR_INT_ENABLE: u32 = 0x04;
const CCCR_CTL: u32 = 0x06;
const CCCR_CTL_RES: u8 = 1 << 3;
const CCCR_BUS_WIDTH: u32 = 0x07;
const CCCR_BUS_WIDTH_4: u8 = 2;
const CCCR_CARD_CAP: u32 = 0x08;
const CARD_CAP_LSC: u8 = 1 << 6;
const CARD_CAP_4BLS: u8 = 1 << 7;
const CCCR_HIGH_SPEED: u32 = 0x13;
const HIGH_SPEED_SUPPORT: u8 = 1 << 0;
const HIGH_SPEED_ENABLE: u8 = 1 << 1;
const fn fbr_block_size(function: u8) -> u32 {
    0x100 * function as u32 + 0x10
}

const OCR_READY: u32 = 1 << 31;
const OCR_VOLTAGES: u32 = 0x00ff_8000;
const ARG_WRITE: u32 = 1 << 31;
const ARG_RAW: u32 = 1 << 27;
const ARG_BLOCK_MODE: u32 = 1 << 27;
const ARG_INCREMENT: u32 = 1 << 26;
const ADDRESS_MASK: u32 = 0x1_ffff;
/// COM_CRC_ERROR, ILLEGAL_COMMAND, ERROR, FUNCTION_NUMBER and OUT_OF_RANGE of
/// the flags of an R5.
const R5_ERRORS: u32 = 0xcb << 8;
const R5_BAD_ARGUMENT: u32 = 0x43 << 8;

const PROBE_HZ: u32 = 400_000;
const DEFAULT_SPEED_HZ: u32 = 25_000_000;
const HIGH_SPEED_HZ: u32 = 50_000_000;
const OP_COND_TRIES: usize = 100;
const OP_COND_DELAY: Duration = Duration::from_millis(10);
const IDLE_DELAY: Duration = Duration::from_millis(20);
const READY_TRIES: usize = 10;
const READY_DELAY: Duration = Duration::from_millis(10);

/// An SDIO card in a slot, selected and with its bus set up.
pub struct Card<H> {
    slot: Slot<H>,
    functions: u8,
    block_sizes: [u16; 8],
}

impl<H: Host> Card<H> {
    /// Brings the card up at 400 kHz on one data line, then switches it to the
    /// width and up to the frequency of `config` that it supports, also high
    /// speed above 25 MHz.
    pub async fn init(host: Arc<SharedHost<H>>, config: Config) -> Result<Self> {
        let slot = Slot::new(host, Config { width: Width::One, frequency_hz: PROBE_HZ, ..config });
        let mut card = Self { slot, functions: 0, block_sizes: [0; 8] };
        // A card that is not in SDIO mode yet does not answer.
        match card.direct(true, 0, CCCR_CTL, CCCR_CTL_RES).await {
            Ok(_) | Err(Error::Timeout | Error::Bus) => {}
            Err(error) => return Err(error),
        }
        card.command(GO_IDLE_STATE, 0, Response::None).await?;
        sleep(IDLE_DELAY).await;
        let ocr = card.command(IO_SEND_OP_COND, 0, Response::R4).await?;
        card.functions = ((ocr >> 28) & 7) as u8;
        if card.functions == 0 {
            return Err(Error::Unsupported);
        }
        let mut ready = false;
        for _ in 0..OP_COND_TRIES {
            if card.command(IO_SEND_OP_COND, ocr & OCR_VOLTAGES, Response::R4).await? & OCR_READY != 0 {
                ready = true;
                break;
            }
            sleep(OP_COND_DELAY).await;
        }
        if !ready {
            return Err(Error::Timeout);
        }
        let rca = card.command(SEND_RELATIVE_ADDR, 0, Response::R6).await? >> 16;
        card.command(SELECT_CARD, rca << 16, Response::R1).await?;

        let capabilities = card.read_byte(0, CCCR_CARD_CAP).await?;
        if config.width != Width::One && (capabilities & CARD_CAP_LSC == 0 || capabilities & CARD_CAP_4BLS != 0) {
            card.write_byte(0, CCCR_BUS_WIDTH, CCCR_BUS_WIDTH_4).await?;
            card.slot.set_width(Width::Four);
        }
        let mut frequency_hz = config.frequency_hz.min(DEFAULT_SPEED_HZ);
        if config.frequency_hz > DEFAULT_SPEED_HZ {
            let high_speed = card.write_byte(0, CCCR_HIGH_SPEED, HIGH_SPEED_ENABLE).await?;
            if high_speed & (HIGH_SPEED_SUPPORT | HIGH_SPEED_ENABLE) == HIGH_SPEED_SUPPORT | HIGH_SPEED_ENABLE {
                frequency_hz = config.frequency_hz.min(HIGH_SPEED_HZ);
            }
        }
        card.slot.set_frequency(frequency_hz);
        if card.read_byte(0, CCCR_CARD_CAP).await? != capabilities {
            return Err(Error::Bus);
        }
        Ok(card)
    }

    /// The I/O functions, without function 0.
    pub fn functions(&self) -> u8 {
        self.functions
    }

    pub fn config(&self) -> &Config {
        self.slot.config()
    }

    pub fn host(&self) -> &Arc<SharedHost<H>> {
        self.slot.host()
    }

    /// Enables `function` and waits until it is ready.
    pub async fn enable_function(&self, function: u8) -> Result<()> {
        self.check_function(function)?;
        let enabled = self.read_byte(0, CCCR_FN_ENABLE).await?;
        self.write_byte(0, CCCR_FN_ENABLE, enabled | 1 << function).await?;
        for _ in 0..READY_TRIES {
            if self.read_byte(0, CCCR_FN_READY).await? & 1 << function != 0 {
                return Ok(());
            }
            sleep(READY_DELAY).await;
        }
        Err(Error::Timeout)
    }

    /// Lets the functions of the bits of `functions`, from bit 1, interrupt.
    pub async fn enable_interrupts(&self, functions: u8) -> Result<()> {
        self.write_byte(0, CCCR_INT_ENABLE, functions | 1).await.map(|_| ())
    }

    /// For block transfers of `function`, 0 included.
    pub async fn set_block_size(&mut self, function: u8, size: u16) -> Result<()> {
        if function != 0 {
            self.check_function(function)?;
        }
        let [low, high] = size.to_le_bytes();
        self.write_byte(0, fbr_block_size(function), low).await?;
        self.write_byte(0, fbr_block_size(function) + 1, high).await?;
        self.block_sizes[usize::from(function)] = size;
        Ok(())
    }

    pub async fn read_byte(&self, function: u8, address: u32) -> Result<u8> {
        self.direct(false, function, address, 0).await
    }

    /// Returns what the register reads after the write.
    pub async fn write_byte(&self, function: u8, address: u32, value: u8) -> Result<u8> {
        self.direct(true, function, address, value).await
    }

    /// Reads `len` bytes into `buffer`: in blocks if `len` is a multiple of the
    /// function's block size, and otherwise as one transfer of up to a block.
    /// The address goes up with the bytes if `increment`.
    pub async fn read(&self, function: u8, address: u32, increment: bool, buffer: Buffer, len: usize) -> (Result<()>, Buffer) {
        self.extended(Direction::Read, function, address, increment, buffer, len).await
    }

    /// Writes the first `len` bytes of `buffer`, as `read` reads.
    pub async fn write(&self, function: u8, address: u32, increment: bool, buffer: Buffer, len: usize) -> (Result<()>, Buffer) {
        self.extended(Direction::Write, function, address, increment, buffer, len).await
    }

    pub async fn card_interrupt(&self) -> Result<H::CardInterrupt> {
        self.slot.card_interrupt().await
    }

    fn check_function(&self, function: u8) -> Result<()> {
        if function == 0 || function > self.functions { Err(Error::InvalidArgument) } else { Ok(()) }
    }

    async fn command(&self, index: u8, argument: u32, response: Response) -> Result<u32> {
        Ok(self.slot.command(&Command { index, argument, response }).await?[0])
    }

    async fn direct(&self, write: bool, function: u8, address: u32, value: u8) -> Result<u8> {
        let argument = if write { ARG_WRITE | ARG_RAW } else { 0 }
            | u32::from(function & 7) << 28
            | (address & ADDRESS_MASK) << 9
            | u32::from(value);
        let response = self.command(IO_RW_DIRECT, argument, Response::R5).await?;
        check_r5(response)?;
        Ok(response as u8)
    }

    async fn extended(
        &self,
        direction: Direction,
        function: u8,
        address: u32,
        increment: bool,
        buffer: Buffer,
        len: usize,
    ) -> (Result<()>, Buffer) {
        let block_size = usize::from(self.block_sizes[usize::from(function & 7)]);
        let blocks = block_size != 0 && len != 0 && len % block_size == 0;
        let count = if blocks { len / block_size } else { len };
        let too_long = if blocks { count > 511 } else { len > 512 || (block_size != 0 && len > block_size) };
        if len == 0 || len > buffer.len() || too_long {
            return (Err(Error::InvalidArgument), buffer);
        }
        let argument = if direction == Direction::Write { ARG_WRITE } else { 0 }
            | u32::from(function & 7) << 28
            | if blocks { ARG_BLOCK_MODE } else { 0 }
            | if increment { ARG_INCREMENT } else { 0 }
            | (address & ADDRESS_MASK) << 9
            | (count as u32 & 0x1ff);
        let command = Command { index: IO_RW_EXTENDED, argument, response: Response::R5 };
        let data = Data { buffer, len, block_size: if blocks { block_size } else { len }, direction };
        let (result, buffer) = self.slot.transfer(&command, data).await;
        (result.and_then(|response| check_r5(response[0])), buffer)
    }
}

fn check_r5(response: u32) -> Result<()> {
    if response & R5_ERRORS == 0 {
        Ok(())
    } else if response & R5_BAD_ARGUMENT != 0 {
        Err(Error::InvalidArgument)
    } else {
        Err(Error::Bus)
    }
}

#[cfg(test)]
mod tests;

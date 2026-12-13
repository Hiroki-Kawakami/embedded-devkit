/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * gSPI of the chip: its registers, the backplane behind a window, and the
 * WLAN function's packets (CYW43439 datasheet, gSPI).
 */

use alloc::vec::Vec;

use devkit::hal::Result;
use devkit::hal::gpio::SyncOutputPin;
use devkit::hal::spi::{self, Device, Operation};

pub const FUNC_BUS: u32 = 0;
pub const FUNC_BACKPLANE: u32 = 1;
pub const FUNC_WLAN: u32 = 2;

pub const REG_BUS_CTRL: u32 = 0x00;
pub const REG_BUS_INTERRUPT: u32 = 0x04;
pub const REG_BUS_INTERRUPT_ENABLE: u32 = 0x06;
pub const REG_BUS_STATUS: u32 = 0x08;
pub const REG_BUS_TEST_RO: u32 = 0x14;
pub const REG_BUS_TEST_RW: u32 = 0x18;
pub const REG_BUS_RESP_DELAY_F1: u32 = 0x1d;

pub const STATUS_F2_RX_READY: u32 = 1 << 5;
pub const STATUS_F2_PKT_AVAILABLE: u32 = 1 << 8;
const STATUS_F2_PKT_LEN_SHIFT: u32 = 9;
const STATUS_F2_PKT_LEN_MASK: u32 = 0x7ff;

const REG_BACKPLANE_ADDRESS_LOW: u32 = 0x1000a;
const REG_BACKPLANE_ADDRESS_MID: u32 = 0x1000b;
const REG_BACKPLANE_ADDRESS_HIGH: u32 = 0x1000c;
const BACKPLANE_ADDRESS_MASK: u32 = 0x7fff;
const BACKPLANE_ADDRESS_32BIT: u32 = 0x8000;
const BACKPLANE_PAGE: usize = 0x1000;
const BACKPLANE_CHUNK: usize = 64;
/// What reads of the backplane start with, as the bus is set up to wait for
/// the backplane.
pub const F1_RESPONSE_DELAY: usize = 16;

fn command(write: bool, function: u32, address: u32, len: usize) -> u32 {
    (write as u32) << 31 | 1 << 30 | (function & 3) << 28 | (address & 0x1ffff) << 11 | (len as u32 & 0x7ff)
}

/// Words go most significant bit first, so each word of little-endian data
/// is sent with its bytes reversed.
fn swap_words(from: &[u8], to: &mut [u8]) {
    for (from, to) in from.chunks(4).zip(to.chunks_mut(4)) {
        let mut word = [0; 4];
        word[..from.len()].copy_from_slice(from);
        word.reverse();
        let n = to.len();
        to.copy_from_slice(&word[..n]);
    }
}

pub struct Gspi<B, S> {
    spi: Device<B, S>,
    window: u32,
    status: u32,
    out: Vec<u8>,
    input: Vec<u8>,
}

impl<B: spi::Bus, S: SyncOutputPin> Gspi<B, S> {
    pub fn new(spi: Device<B, S>) -> Self {
        Self { spi, window: u32::MAX, status: 0, out: Vec::new(), input: Vec::new() }
    }

    pub fn reset(&mut self) {
        self.window = u32::MAX;
        self.status = 0;
    }

    /// Of the status word that came with the last transaction: the length of
    /// the packet that the WLAN function has.
    pub fn packet_len(&self) -> Option<usize> {
        (self.status & STATUS_F2_PKT_AVAILABLE != 0)
            .then(|| ((self.status >> STATUS_F2_PKT_LEN_SHIFT) & STATUS_F2_PKT_LEN_MASK) as usize)
    }

    async fn write(&mut self, cmd: u32, data: &[u8]) -> Result<()> {
        let len = data.len().div_ceil(4) * 4;
        self.out.clear();
        self.out.extend_from_slice(&cmd.to_be_bytes());
        self.out.resize(4 + len, 0);
        swap_words(data, &mut self.out[4..]);
        let mut status = [0; 4];
        self.spi.transaction(&mut [Operation::Write(&self.out), Operation::Read(&mut status)]).await?;
        self.status = u32::from_be_bytes(status);
        Ok(())
    }

    async fn read(&mut self, cmd: u32, skip: usize, data: &mut [u8]) -> Result<()> {
        let len = data.len().div_ceil(4) * 4;
        self.input.clear();
        self.input.resize(skip + len + 4, 0);
        self.spi.transaction(&mut [Operation::Write(&cmd.to_be_bytes()), Operation::Read(&mut self.input)]).await?;
        swap_words(&self.input[skip..skip + len], data);
        let status = &self.input[skip + len..];
        self.status = u32::from_be_bytes([status[0], status[1], status[2], status[3]]);
        Ok(())
    }

    /// Before the bus is set up for 32-bit words, it takes 16-bit ones.
    pub async fn read32_swapped(&mut self, address: u32) -> Result<u32> {
        let cmd = command(false, FUNC_BUS, address, 4).rotate_left(16);
        let mut input = [0; 8];
        self.spi.transaction(&mut [Operation::Write(&cmd.to_be_bytes()), Operation::Read(&mut input)]).await?;
        Ok(u32::from_be_bytes([input[0], input[1], input[2], input[3]]).rotate_left(16))
    }

    pub async fn write32_swapped(&mut self, address: u32, value: u32) -> Result<()> {
        let mut out = [0; 8];
        out[..4].copy_from_slice(&command(true, FUNC_BUS, address, 4).rotate_left(16).to_be_bytes());
        out[4..].copy_from_slice(&value.rotate_left(16).to_be_bytes());
        let mut status = [0; 4];
        self.spi.transaction(&mut [Operation::Write(&out), Operation::Read(&mut status)]).await
    }

    async fn readn(&mut self, function: u32, address: u32, len: usize) -> Result<u32> {
        let skip = if function == FUNC_BACKPLANE { F1_RESPONSE_DELAY } else { 0 };
        let mut word = [0; 4];
        self.read(command(false, function, address, len), skip, &mut word).await?;
        Ok(u32::from_le_bytes(word))
    }

    async fn writen(&mut self, function: u32, address: u32, value: u32, len: usize) -> Result<()> {
        self.write(command(true, function, address, len), &value.to_le_bytes()).await
    }

    pub async fn read8(&mut self, function: u32, address: u32) -> Result<u8> {
        Ok(self.readn(function, address, 1).await? as u8)
    }

    pub async fn read16(&mut self, function: u32, address: u32) -> Result<u16> {
        Ok(self.readn(function, address, 2).await? as u16)
    }

    pub async fn read32(&mut self, function: u32, address: u32) -> Result<u32> {
        self.readn(function, address, 4).await
    }

    pub async fn write8(&mut self, function: u32, address: u32, value: u8) -> Result<()> {
        self.writen(function, address, value.into(), 1).await
    }

    pub async fn write16(&mut self, function: u32, address: u32, value: u16) -> Result<()> {
        self.writen(function, address, value.into(), 2).await
    }

    async fn set_window(&mut self, address: u32) -> Result<()> {
        let window = address & !BACKPLANE_ADDRESS_MASK;
        for (shift, register) in
            [(24, REG_BACKPLANE_ADDRESS_HIGH), (16, REG_BACKPLANE_ADDRESS_MID), (8, REG_BACKPLANE_ADDRESS_LOW)]
        {
            if (window >> shift) as u8 != (self.window >> shift) as u8 || self.window == u32::MAX {
                self.write8(FUNC_BACKPLANE, register, (window >> shift) as u8).await?;
            }
        }
        self.window = window;
        Ok(())
    }

    fn backplane_address(address: u32, len: usize) -> u32 {
        let address = address & BACKPLANE_ADDRESS_MASK;
        if len == 4 { address | BACKPLANE_ADDRESS_32BIT } else { address }
    }

    pub async fn bp_read8(&mut self, address: u32) -> Result<u8> {
        self.set_window(address).await?;
        Ok(self.readn(FUNC_BACKPLANE, Self::backplane_address(address, 1), 1).await? as u8)
    }

    pub async fn bp_read16(&mut self, address: u32) -> Result<u16> {
        self.set_window(address).await?;
        Ok(self.readn(FUNC_BACKPLANE, Self::backplane_address(address, 2), 2).await? as u16)
    }

    pub async fn bp_write8(&mut self, address: u32, value: u8) -> Result<()> {
        self.set_window(address).await?;
        self.writen(FUNC_BACKPLANE, Self::backplane_address(address, 1), value.into(), 1).await
    }

    pub async fn bp_write32(&mut self, address: u32, value: u32) -> Result<()> {
        self.set_window(address).await?;
        self.writen(FUNC_BACKPLANE, Self::backplane_address(address, 4), value, 4).await
    }

    /// `address` is a multiple of 4.
    pub async fn bp_write(&mut self, mut address: u32, mut data: &[u8]) -> Result<()> {
        while !data.is_empty() {
            let page_left = BACKPLANE_PAGE - (address as usize & (BACKPLANE_PAGE - 1));
            let len = data.len().min(BACKPLANE_CHUNK).min(page_left);
            self.set_window(address).await?;
            let cmd = command(true, FUNC_BACKPLANE, (address & BACKPLANE_ADDRESS_MASK) | BACKPLANE_ADDRESS_32BIT, len);
            self.write(cmd, &data[..len]).await?;
            address += len as u32;
            data = &data[len..];
        }
        Ok(())
    }

    /// `address` is a multiple of 4.
    pub async fn bp_read(&mut self, mut address: u32, mut data: &mut [u8]) -> Result<()> {
        while !data.is_empty() {
            let page_left = BACKPLANE_PAGE - (address as usize & (BACKPLANE_PAGE - 1));
            let len = data.len().min(BACKPLANE_CHUNK).min(page_left);
            self.set_window(address).await?;
            let cmd = command(false, FUNC_BACKPLANE, (address & BACKPLANE_ADDRESS_MASK) | BACKPLANE_ADDRESS_32BIT, len);
            let (now, rest) = data.split_at_mut(len);
            self.read(cmd, F1_RESPONSE_DELAY, now).await?;
            address += len as u32;
            data = rest;
        }
        Ok(())
    }

    /// A packet of the WLAN function, padded to whole words.
    pub async fn wlan_read(&mut self, data: &mut [u8]) -> Result<()> {
        self.read(command(false, FUNC_WLAN, 0, data.len()), 0, data).await
    }

    pub async fn wlan_write(&mut self, data: &[u8]) -> Result<()> {
        self.write(command(true, FUNC_WLAN, 0, data.len()), data).await
    }
}

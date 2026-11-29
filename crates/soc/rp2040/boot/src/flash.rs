/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Fast execute-in-place reads, by the target's `flash-type`. See pico-sdk's
 * boot2_w25q080.S for the W25Q sequence.
 */

/// The slow 03h read that boot2 enabled.
#[cfg(devkit_flash_type = "generic")]
pub fn init() {}

#[cfg(devkit_flash_type = "w25q")]
pub use w25q::init;

#[cfg(devkit_flash_type = "w25q")]
mod w25q {
    use core::ptr::{with_exposed_provenance, with_exposed_provenance_mut};

    const PADS_QSPI: usize = 0x4002_0000;
    const PAD_SCLK: usize = PADS_QSPI + 0x04;
    const PAD_SD: [usize; 4] = [PADS_QSPI + 0x08, PADS_QSPI + 0x0c, PADS_QSPI + 0x10, PADS_QSPI + 0x14];
    const PAD_SLEWFAST: u32 = 1 << 0;
    const PAD_SCHMITT: u32 = 1 << 1;
    const PAD_DRIVE_8MA: u32 = 2 << 4;

    const SSI: usize = 0x1800_0000;
    const CTRLR0: usize = SSI;
    const CTRLR1: usize = SSI + 0x04;
    const SSIENR: usize = SSI + 0x08;
    const BAUDR: usize = SSI + 0x14;
    const SR: usize = SSI + 0x28;
    const DR0: usize = SSI + 0x60;
    const RX_SAMPLE_DLY: usize = SSI + 0xf0;
    const SPI_CTRLR0: usize = SSI + 0xf4;

    const CTRLR0_TMOD_EEPROM_READ: u32 = 3 << 8;
    const CTRLR0_DFS_32_LSB: u32 = 16;
    const CTRLR0_SPI_FRF_QUAD: u32 = 2 << 21;
    const SR_BUSY: u32 = 1 << 0;
    const SR_TFE: u32 = 1 << 2;

    const SPI_CTRLR0_1C2A: u32 = 1;
    const SPI_CTRLR0_2C2A: u32 = 2;
    const SPI_CTRLR0_ADDRESS_AND_MODE_32BIT: u32 = 8 << 2;
    const SPI_CTRLR0_WAIT_4_CLOCKS: u32 = 4 << 11;
    const SPI_CTRLR0_READ: u32 = SPI_CTRLR0_ADDRESS_AND_MODE_32BIT | SPI_CTRLR0_WAIT_4_CLOCKS;
    const SPI_CTRLR0_INST_8BIT: u32 = 2 << 8;
    const SPI_CTRLR0_XIP_CMD_LSB: u32 = 24;

    const WRITE_STATUS: u8 = 0x01;
    const READ_STATUS1: u8 = 0x05;
    const WRITE_ENABLE: u8 = 0x06;
    const READ_STATUS2: u8 = 0x35;
    const READ_QUAD_IO: u32 = 0xeb;
    const STATUS1_BUSY: u8 = 1 << 0;
    const STATUS2_QUAD_ENABLE: u8 = 1 << 1;
    const MODE_CONTINUOUS_READ: u32 = 0xa0;

    const CLOCK_DIVIDER: u32 = 2;

    fn read(register: usize) -> u32 {
        unsafe { with_exposed_provenance::<u32>(register).read_volatile() }
    }

    fn write(register: usize, value: u32) {
        unsafe { with_exposed_provenance_mut::<u32>(register).write_volatile(value) }
    }

    fn wait() {
        while read(SR) & (SR_TFE | SR_BUSY) != SR_TFE {}
    }

    /// Sends `bytes` and returns the last byte received.
    fn transfer(bytes: &[u8]) -> u8 {
        for &byte in bytes {
            write(DR0, byte.into());
        }
        wait();
        bytes.iter().fold(0, |_, _| read(DR0) as u8)
    }

    fn enable_quad() {
        let status2 = transfer(&[READ_STATUS2, 0]);
        if status2 & STATUS2_QUAD_ENABLE != 0 {
            return;
        }
        let status1 = transfer(&[READ_STATUS1, 0]);
        transfer(&[WRITE_ENABLE]);
        // Both registers, because older chips have no command for the second alone.
        transfer(&[WRITE_STATUS, status1, status2 | STATUS2_QUAD_ENABLE]);
        while transfer(&[READ_STATUS1, 0]) & STATUS1_BUSY != 0 {}
    }

    /// Must not run from flash, which is unreadable meanwhile.
    pub fn init() {
        write(PAD_SCLK, PAD_DRIVE_8MA | PAD_SLEWFAST);
        let pad = read(PAD_SD[0]) & !PAD_SCHMITT;
        for register in PAD_SD {
            write(register, pad);
        }

        write(SSIENR, 0);
        write(BAUDR, CLOCK_DIVIDER);
        write(RX_SAMPLE_DLY, 1);
        write(CTRLR0, 7 << CTRLR0_DFS_32_LSB);
        write(SSIENR, 1);
        enable_quad();

        // One read that does send the command puts the flash in continuous read mode.
        write(SSIENR, 0);
        write(CTRLR0, CTRLR0_SPI_FRF_QUAD | 31 << CTRLR0_DFS_32_LSB | CTRLR0_TMOD_EEPROM_READ);
        write(CTRLR1, 0);
        write(SPI_CTRLR0, SPI_CTRLR0_READ | SPI_CTRLR0_INST_8BIT | SPI_CTRLR0_1C2A);
        write(SSIENR, 1);
        write(DR0, READ_QUAD_IO);
        write(DR0, MODE_CONTINUOUS_READ);
        wait();

        write(SSIENR, 0);
        write(SPI_CTRLR0, MODE_CONTINUOUS_READ << SPI_CTRLR0_XIP_CMD_LSB | SPI_CTRLR0_READ | SPI_CTRLR0_2C2A);
        write(SSIENR, 1);
    }
}

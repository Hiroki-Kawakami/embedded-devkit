/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * W25Q flash: quad reads with continuous read mode (EBh). See pico-sdk's
 * boot2_w25q080.S.
 */

use crate::regs::pads_qspi::GpioQspiSclk;
use crate::regs::ssi::{Ctrlr0, SpiCtrlr0};
use crate::regs::{PADS_QSPI, SSI};

const DRIVE_8MA: u32 = 2;
const CLOCK_DIVIDER: u32 = 2;
const SAMPLE_DELAY: u32 = 1;

const TMOD_EEPROM_READ: u32 = 3;
const SPI_FRF_QUAD: u32 = 2;
const TRANS_TYPE_1C2A: u32 = 1;
const TRANS_TYPE_2C2A: u32 = 2;
const INST_L_8BIT: u32 = 2;
/// 24 address bits and 8 mode bits, in units of 4 bits.
const ADDR_L_32BIT: u32 = 8;
const WAIT_CYCLES: u32 = 4;

const WRITE_STATUS: u8 = 0x01;
const READ_STATUS1: u8 = 0x05;
const WRITE_ENABLE: u8 = 0x06;
const READ_STATUS2: u8 = 0x35;
const READ_QUAD_IO: u32 = 0xeb;
const STATUS1_BUSY: u8 = 1 << 0;
const STATUS2_QUAD_ENABLE: u8 = 1 << 1;
const MODE_CONTINUOUS_READ: u32 = 0xa0;

const SR_BUSY: u32 = 1 << 0;
const SR_TFE: u32 = 1 << 2;
const SCHMITT: u32 = 1 << 1;

const PADS: usize = PADS_QSPI.voltage_select().address();
const SCLK: u32 = {
    let mut sclk = GpioQspiSclk(0);
    sclk.set_drive(DRIVE_8MA);
    sclk.set_slewfast(true);
    sclk.0
};
const QUAD_READ: u32 = {
    let mut ctrlr0 = Ctrlr0(0);
    ctrlr0.set_spi_frf(SPI_FRF_QUAD);
    ctrlr0.set_dfs_32(32 - 1);
    ctrlr0.set_tmod(TMOD_EEPROM_READ);
    ctrlr0.0
};
const READ_WITH_COMMAND: u32 = {
    let mut spi = SpiCtrlr0(0);
    spi.set_addr_l(ADDR_L_32BIT);
    spi.set_wait_cycles(WAIT_CYCLES);
    spi.set_inst_l(INST_L_8BIT);
    spi.set_trans_type(TRANS_TYPE_1C2A);
    spi.0
};
const READ_CONTINUOUS: u32 = {
    let mut spi = SpiCtrlr0(0);
    spi.set_addr_l(ADDR_L_32BIT);
    spi.set_wait_cycles(WAIT_CYCLES);
    spi.set_xip_cmd(MODE_CONTINUOUS_READ);
    spi.set_trans_type(TRANS_TYPE_2C2A);
    spi.0
};

const fn ssi(register: usize) -> usize {
    register - SSI.ctrlr0().address()
}

unsafe extern "C" {
    fn devkit_rp2040_fast_reads();
}

// One read that does send the command puts the flash in continuous read mode,
// in which later reads need not. The quad enable bit of the flash has to be
// set.
core::arch::global_asm!(
    ".section .code.ram.devkit_rp2040_fast_reads, \"ax\"",
    ".global devkit_rp2040_fast_reads",
    ".thumb_func",
    "devkit_rp2040_fast_reads:",
    "push {{r4, lr}}",
    "ldr r3, ={pads}",
    "ldr r0, ={sclk}",
    "str r0, [r3, #{sclk_pad}]",
    "ldr r0, [r3, #{sd_pads}]",
    "movs r1, #{schmitt}",
    "bics r0, r1",
    "str r0, [r3, #{sd_pads}]",
    "str r0, [r3, #{sd_pads} + 4]",
    "str r0, [r3, #{sd_pads} + 8]",
    "str r0, [r3, #{sd_pads} + 12]",
    "ldr r3, ={ssi}",
    "ldr r4, ={ssi_high}",
    "movs r1, #0",
    "str r1, [r3, #{ssienr}]",
    "movs r1, #{divider}",
    "str r1, [r3, #{baudr}]",
    "movs r1, #{delay}",
    "str r1, [r4]",
    "ldr r1, ={quad_read}",
    "str r1, [r3, #{ctrlr0}]",
    "movs r1, #0",
    "str r1, [r3, #{ctrlr1}]",
    "ldr r1, ={read_with_command}",
    "str r1, [r4, #{spi_ctrlr0}]",
    "movs r1, #1",
    "str r1, [r3, #{ssienr}]",
    "movs r1, #{read_quad_io}",
    "str r1, [r3, #{dr0}]",
    "movs r1, #{continuous}",
    "str r1, [r3, #{dr0}]",
    "1:",
    "ldr r1, [r3, #{sr}]",
    "movs r2, #{busy_or_empty}",
    "ands r1, r2",
    "cmp r1, #{empty}",
    "bne 1b",
    "movs r1, #0",
    "str r1, [r3, #{ssienr}]",
    "ldr r1, ={read_continuous}",
    "str r1, [r4, #{spi_ctrlr0}]",
    "movs r1, #1",
    "str r1, [r3, #{ssienr}]",
    "pop {{r4, pc}}",
    ".ltorg",
    pads = const PADS,
    sclk = const SCLK,
    sclk_pad = const PADS_QSPI.gpio_qspi_sclk().address() - PADS,
    sd_pads = const PADS_QSPI.gpio_qspi_sd(0).address() - PADS,
    schmitt = const SCHMITT,
    ssi = const SSI.ctrlr0().address(),
    ssi_high = const SSI.rx_sample_dly().address(),
    ssienr = const ssi(SSI.ssienr().address()),
    divider = const CLOCK_DIVIDER,
    baudr = const ssi(SSI.baudr().address()),
    delay = const SAMPLE_DELAY,
    quad_read = const QUAD_READ,
    ctrlr0 = const ssi(SSI.ctrlr0().address()),
    ctrlr1 = const ssi(SSI.ctrlr1().address()),
    read_with_command = const READ_WITH_COMMAND,
    spi_ctrlr0 = const SSI.spi_ctrlr0().address() - SSI.rx_sample_dly().address(),
    read_quad_io = const READ_QUAD_IO,
    dr0 = const ssi(SSI.dr0().address()),
    continuous = const MODE_CONTINUOUS_READ,
    sr = const ssi(SSI.sr().address()),
    busy_or_empty = const SR_BUSY | SR_TFE,
    empty = const SR_TFE,
    read_continuous = const READ_CONTINUOUS,
);

fn wait() {
    loop {
        let status = SSI.sr().read();
        if status.tfe() && !status.busy() {
            break;
        }
    }
}

/// Sends `bytes` and returns the last byte received.
fn transfer(bytes: &[u8]) -> u8 {
    for &byte in bytes {
        SSI.dr0().write_value(byte.into());
    }
    wait();
    bytes.iter().fold(0, |_, _| SSI.dr0().read() as u8)
}

/// Sets the quad enable bit, which is non-volatile, if it is not set yet.
fn enable_quad() {
    SSI.ssienr().write(|w| w.set_ssi_en(false));
    SSI.baudr().write(|w| w.set_sckdv(CLOCK_DIVIDER));
    SSI.rx_sample_dly().write(|w| w.set_rsd(SAMPLE_DELAY));
    SSI.ctrlr0().write(|w| w.set_dfs_32(8 - 1));
    SSI.ssienr().write(|w| w.set_ssi_en(true));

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

/// Sets up the flash and fast reads in place, as a bootloader does once. Must
/// not run from flash.
pub fn init_fast_reads() {
    enable_quad();
    unsafe { devkit_rp2040_fast_reads() };
}

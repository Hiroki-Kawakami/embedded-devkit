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
    use devkit::soc::regs::ssi::SpiCtrlr0;
    use devkit::soc::regs::{PADS_QSPI, SSI};

    const DRIVE_8MA: u32 = 2;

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

    const CLOCK_DIVIDER: u32 = 2;

    fn enable(enable: bool) {
        SSI.ssienr().write(|w| w.set_ssi_en(enable));
    }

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

    fn set_read(w: &mut SpiCtrlr0) {
        w.set_addr_l(ADDR_L_32BIT);
        w.set_wait_cycles(WAIT_CYCLES);
    }

    /// Must not run from flash, which is unreadable meanwhile.
    pub fn init() {
        PADS_QSPI.gpio_qspi_sclk().write(|w| {
            w.set_drive(DRIVE_8MA);
            w.set_slewfast(true);
        });
        let mut pad = PADS_QSPI.gpio_qspi_sd(0).read();
        pad.set_schmitt(false);
        for n in 0..4 {
            PADS_QSPI.gpio_qspi_sd(n).write_value(pad);
        }

        enable(false);
        SSI.baudr().write(|w| w.set_sckdv(CLOCK_DIVIDER));
        SSI.rx_sample_dly().write(|w| w.set_rsd(1));
        SSI.ctrlr0().write(|w| w.set_dfs_32(8 - 1));
        enable(true);
        enable_quad();

        // One read that does send the command puts the flash in continuous read mode.
        enable(false);
        SSI.ctrlr0().write(|w| {
            w.set_spi_frf(SPI_FRF_QUAD);
            w.set_dfs_32(32 - 1);
            w.set_tmod(TMOD_EEPROM_READ);
        });
        SSI.ctrlr1().write(|w| w.set_ndf(0));
        SSI.spi_ctrlr0().write(|w| {
            set_read(w);
            w.set_inst_l(INST_L_8BIT);
            w.set_trans_type(TRANS_TYPE_1C2A);
        });
        enable(true);
        SSI.dr0().write_value(READ_QUAD_IO);
        SSI.dr0().write_value(MODE_CONTINUOUS_READ);
        wait();

        enable(false);
        SSI.spi_ctrlr0().write(|w| {
            set_read(w);
            w.set_xip_cmd(MODE_CONTINUOUS_READ);
            w.set_trans_type(TRANS_TYPE_2C2A);
        });
        enable(true);
    }
}

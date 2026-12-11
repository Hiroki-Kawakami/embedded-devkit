/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The DW_apb_ssi, a SPI master, by polling.
 */

pub mod regs;

/// An SSI's registers, which its owner has.
#[derive(Clone, Copy)]
pub struct Ssi {
    regs: regs::Ssi,
}

impl Ssi {
    /// # Safety
    /// `address` must be that of a DW_apb_ssi.
    pub const unsafe fn new(address: usize) -> Self {
        Self { regs: unsafe { regs::Ssi::new(address) } }
    }

    pub const fn regs(self) -> regs::Ssi {
        self.regs
    }

    /// Sets up standard SPI with frames of 8 bits, its clock divided by
    /// `divider`, sampling `sample_delay` of its cycles late.
    pub fn configure(self, divider: u32, sample_delay: u32) {
        self.regs.ssienr().write(|w| w.set_ssi_en(false));
        self.regs.baudr().write(|w| w.set_sckdv(divider));
        self.regs.rx_sample_dly().write(|w| w.set_rsd(sample_delay));
        self.regs.ctrlr0().write(|w| w.set_dfs_32(8 - 1));
        self.regs.ssienr().write(|w| w.set_ssi_en(true));
    }

    fn wait(self) {
        loop {
            let status = self.regs.sr().read();
            if status.tfe() && !status.busy() {
                break;
            }
        }
    }

    /// Sends `bytes` in one transfer, which has to fit into the FIFOs, and
    /// returns the last byte received.
    pub fn transfer(self, bytes: &[u8]) -> u8 {
        for &byte in bytes {
            self.regs.dr0().write(|w| w.0 = byte.into());
        }
        self.wait();
        bytes.iter().fold(0, |_, _| self.regs.dr0().read().0 as u8)
    }
}

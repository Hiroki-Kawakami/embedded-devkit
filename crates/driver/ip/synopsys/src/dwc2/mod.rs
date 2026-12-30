/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The DWC2, a USB 2.0 OTG controller (DWC_otg): what its modes share.
 */

pub mod device;
pub mod host;
pub mod regs;

use devkit::hal::{Error, Result};
use devkit::thread;
use devkit::time::{Duration, Instant};
use regs::Dwc2;

const ALL_TX_FIFOS: u32 = 0x10;
const RESET_TIMEOUT: Duration = Duration::from_millis(100);
/// Long enough for the core to take the mode it is forced into.
const FORCE_MODE_DELAY: Duration = Duration::from_millis(25);
/// Reads of a register before a wait in a critical section is given up.
const SPIN_LIMIT: u32 = 100_000;
/// The core that clears its reset bit by itself no longer.
const CORE_REV_4_20A: u32 = 0x4f54_420a;
const TIMEOUT_CALIBRATION: u32 = 5;

/// The transceiver that the SoC has connected to the controller.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phy {
    /// The dedicated one for full and low speed, at 48 MHz.
    FullSpeed,
    /// One for all speeds, by UTMI+ with 16 bits.
    Utmi16,
}

/// What the SoC's controller was made with.
#[derive(Clone, Copy)]
pub struct Parameters {
    pub phy: Phy,
    /// Endpoint numbers, with 0.
    pub endpoints: usize,
    /// TX FIFOs, with that of EP0.
    pub tx_fifos: usize,
    /// The words of the FIFO memory.
    pub fifo_words: usize,
}

/// Memory for the DMA that the SoC gives, aligned to 4 bytes: where the CPU
/// accesses it without its caches, and the address that the controller has for
/// it.
#[derive(Clone, Copy)]
pub struct Memory {
    pub cpu: *mut u8,
    pub dma: u32,
    pub len: usize,
}

/// Before the core is reset, which needs the clock of the PHY, and after it.
fn select_phy(regs: Dwc2, phy: Phy) {
    regs.gusbcfg().modify(|w| {
        w.set_full_speed_phy(phy == Phy::FullSpeed);
        if phy == Phy::Utmi16 {
            w.set_ulpi(false);
            w.set_utmi_16_bits(true);
            w.set_timeout_calibration(TIMEOUT_CALIBRATION);
        }
    });
}

/// Spins until `done`, for what the core does at once.
fn settle(what: &str, done: impl Fn() -> bool) {
    for _ in 0..SPIN_LIMIT {
        if done() {
            return;
        }
        core::hint::spin_loop();
    }
    devkit::error!("USB: {what} did not finish");
}

fn reset_core(regs: Dwc2) -> Result<()> {
    let wait = |done: &dyn Fn() -> bool| {
        let start = Instant::now();
        while !done() {
            if start.elapsed() > RESET_TIMEOUT {
                devkit::error!("USB: the core does not reset");
                return Err(Error::Timeout);
            }
        }
        Ok(())
    };
    wait(&|| regs.grstctl().read().ahb_idle())?;
    regs.grstctl().modify(|w| w.set_core_reset(true));
    if regs.gsnpsid().read().0 < CORE_REV_4_20A {
        wait(&|| !regs.grstctl().read().core_reset())?;
    } else {
        wait(&|| regs.grstctl().read().core_reset_done())?;
        regs.grstctl().modify(|w| {
            w.set_core_reset(false);
            w.set_core_reset_done(true);
        });
    }
    wait(&|| regs.grstctl().read().ahb_idle())
}

/// Blocks the calling thread for `FORCE_MODE_DELAY`.
fn force_mode(regs: Dwc2, host: bool) {
    regs.gusbcfg().modify(|w| {
        w.set_force_host(host);
        w.set_force_device(!host);
    });
    thread::sleep(FORCE_MODE_DELAY);
}

fn flush_tx(regs: Dwc2, fifo: u32) {
    regs.grstctl().write(|w| {
        w.set_tx_fifo(fifo);
        w.set_tx_flush(true);
    });
    settle("flushing a TX FIFO", || !regs.grstctl().read().tx_flush());
}

fn flush_rx(regs: Dwc2) {
    regs.grstctl().write(|w| w.set_rx_flush(true));
    settle("flushing the RX FIFO", || !regs.grstctl().read().rx_flush());
}

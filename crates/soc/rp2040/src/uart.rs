/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

mod buffered;

use core::fmt;

pub use buffered::{BufferConfig, BufferError, Errors, UartRx, UartTx};
use devkit_core::claim::{Claim, Claims};
use devkit_core::hal::{self, Error};

use crate::clocks::PERI_CLOCK_HZ;
use crate::gpio::{Function, Pin};
use crate::regs::resets::Reset;
use crate::regs::{self, UART0, UART1};
use crate::resets;

const WORD_LENGTH_8: u32 = 3;

static CLAIMS: Claims = Claims::new();

pub struct Config {
    pub tx: usize,
    pub rx: usize,
    pub baud_rate: u32,
    /// Receives what is transmitted, instead of what is on the RX pin.
    pub loopback: bool,
}

/// A UART and its pins, 8N1. It stops when this is dropped, once what is in
/// its FIFO is transmitted.
pub struct Uart {
    id: UartId,
    baud_rate: u32,
    _tx: Pin,
    _rx: Pin,
    _claim: Claim,
}

impl Uart {
    /// The clocks must be set up. `InvalidArgument` if the pins or the baud
    /// rate do not suit this UART.
    pub fn new(id: UartId, config: &Config) -> hal::Result<Self> {
        let tx_pins = match id {
            UartId::Uart0 => [0, 12, 16, 28],
            UartId::Uart1 => [4, 8, 20, 24],
        };
        if !tx_pins.contains(&config.tx) || !tx_pins.iter().any(|tx| tx + 1 == config.rx) {
            return Err(Error::InvalidArgument);
        }
        let (integer, fraction) = divider(PERI_CLOCK_HZ, config.baud_rate).ok_or(Error::InvalidArgument)?;

        let claim = CLAIMS.claim(id as usize)?;
        let mut tx = Pin::new(config.tx)?;
        let mut rx = Pin::new(config.rx)?;

        resets::cycle(|w| id.set_reset(w));
        let regs = id.regs();
        regs.ibrd().write(|w| w.set_baud_divint(integer));
        regs.fbrd().write(|w| w.set_baud_divfrac(fraction));
        // The divider takes effect with this write.
        regs.lcr_h().write(|w| {
            w.set_wlen(WORD_LENGTH_8);
            w.set_fen(true);
        });
        regs.cr().write(|w| {
            w.set_uarten(true);
            w.set_txe(true);
            w.set_lbe(config.loopback);
        });

        tx.set_function(Function::Uart);
        rx.set_function(Function::Uart);
        Ok(Self { id, baud_rate: config.baud_rate, _tx: tx, _rx: rx, _claim: claim })
    }
}

impl Drop for Uart {
    fn drop(&mut self) {
        self.id.flush();
        resets::hold(|w| self.id.set_reset(w));
    }
}

/// Transmits by polling, for consoles, without owning the UART: there must be
/// a `Uart` of it, whoever has it.
#[derive(Clone, Copy)]
pub enum UartId {
    Uart0,
    Uart1,
}

impl UartId {
    const fn regs(self) -> regs::uart::Uart {
        match self {
            Self::Uart0 => UART0,
            Self::Uart1 => UART1,
        }
    }

    fn set_reset(self, w: &mut Reset) {
        match self {
            Self::Uart0 => w.set_uart0(true),
            Self::Uart1 => w.set_uart1(true),
        }
    }

    /// Waits for room in the FIFO, but not for the end of the transmission.
    pub fn write(self, bytes: &[u8]) {
        let regs = self.regs();
        for &byte in bytes {
            while regs.fr().read().txff() {}
            regs.dr().write(|w| w.set_data(byte.into()));
        }
    }

    /// Waits until everything is transmitted.
    pub fn flush(self) {
        while self.regs().fr().read().busy() {}
    }
}

/// Text: sends `\n` as `\r\n`.
impl fmt::Write for UartId {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for (i, line) in s.split('\n').enumerate() {
            if i > 0 {
                self.write(b"\r\n");
            }
            self.write(line.as_bytes());
        }
        Ok(())
    }
}

/// The integer part and the 64ths of `clock / (16 * baud_rate)`, if the
/// divider can be that.
fn divider(clock: u32, baud_rate: u32) -> Option<(u32, u32)> {
    let divider = (clock * 4 + baud_rate / 2).checked_div(baud_rate)?;
    (1 << 6..=0xffff << 6).contains(&divider).then_some((divider >> 6, divider & 0x3f))
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::fmt;

use crate::clocks::PERI_CLOCK_HZ;
use crate::gpio::{self, Function};
use crate::regs::{self, UART0, UART1};
use crate::resets;

const WORD_LENGTH_8: u32 = 3;

pub struct Config {
    pub tx: usize,
    pub rx: usize,
    pub baud_rate: u32,
}

/// Transmits, 8N1. `init` must be called first.
#[derive(Clone, Copy)]
pub enum Uart {
    Uart0,
    Uart1,
}

impl Uart {
    const fn regs(self) -> regs::uart::Uart {
        match self {
            Self::Uart0 => UART0,
            Self::Uart1 => UART1,
        }
    }

    /// The clocks must be set up. Panics if the pins or the baud rate do not
    /// suit this UART.
    pub fn init(self, config: &Config) {
        let first_tx = match self {
            Self::Uart0 => [0, 12, 16, 28],
            Self::Uart1 => [4, 8, 20, 24],
        };
        assert!(first_tx.contains(&config.tx), "not a TX pin of this UART");
        assert!(first_tx.iter().any(|tx| tx + 1 == config.rx), "not an RX pin of this UART");

        resets::cycle(|w| match self {
            Self::Uart0 => w.set_uart0(true),
            Self::Uart1 => w.set_uart1(true),
        });
        let (integer, fraction) = divider(PERI_CLOCK_HZ, config.baud_rate);
        let regs = self.regs();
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
        });

        gpio::set_function(config.tx, Function::Uart);
        gpio::set_function(config.rx, Function::Uart);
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
impl fmt::Write for Uart {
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

/// The integer part and the 64ths of `clock / (16 * baud_rate)`.
fn divider(clock: u32, baud_rate: u32) -> (u32, u32) {
    let divider = (clock * 4 + baud_rate / 2) / baud_rate;
    assert!((1 << 6..=0xffff << 6).contains(&divider), "baud rate out of range");
    (divider >> 6, divider & 0x3f)
}

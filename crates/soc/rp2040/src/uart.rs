/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

mod buffered;

use core::fmt;

pub use buffered::{BufferConfig, BufferError, Errors, UartRx, UartTx};
use devkit_core::claim::{Claim, Claims};
use devkit_core::hal::{self, Error};

use crate::clocks::{self, PERI_CLOCK_HZ};
use crate::gpio::{self, Function, Pin};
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
        if !id.tx_pins().contains(&config.tx) || !id.tx_pins().iter().any(|tx| tx + 1 == config.rx) {
            return Err(Error::InvalidArgument);
        }
        let divider = divider(PERI_CLOCK_HZ, config.baud_rate).ok_or(Error::InvalidArgument)?;

        let claim = CLAIMS.claim(id as usize)?;
        let mut tx = Pin::new(config.tx)?;
        let mut rx = Pin::new(config.rx)?;

        id.start(divider, config.loopback);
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

/// Transmits by polling, for consoles, without owning the UART: a `Uart` of
/// it, whoever has it, or `configure` has to have started it.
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

    const fn tx_pins(self) -> [usize; 4] {
        match self {
            Self::Uart0 => [0, 12, 16, 28],
            Self::Uart1 => [4, 8, 20, 24],
        }
    }

    /// Resets it, and starts it with `divider` from `divider()`.
    fn start(self, (integer, fraction): (u32, u32), loopback: bool) {
        resets::cycle(|w| self.set_reset(w));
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
            w.set_lbe(loopback);
        });
    }

    /// Starts it, 8N1, transmitting on pin `tx`, without owning either: for
    /// consoles before anything owns them, as that of a bootloader. A `Uart`
    /// made later takes them over. `Unsupported` while clk_peri is not from
    /// the PLL.
    pub fn configure(self, tx: usize, baud_rate: u32) -> hal::Result<()> {
        if !self.tx_pins().contains(&tx) {
            return Err(Error::InvalidArgument);
        }
        let clock = clocks::peri_hz().ok_or(Error::Unsupported)?;
        let divider = divider(clock, baud_rate).ok_or(Error::InvalidArgument)?;
        self.start(divider, false);
        gpio::set_function_unowned(tx, Function::Uart);
        Ok(())
    }

    /// Whether it is out of reset and on.
    pub fn is_enabled(self) -> bool {
        !resets::is_held(|w| self.set_reset(w)) && self.regs().cr().read().uarten()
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

impl fmt::Write for UartId {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write(s.as_bytes());
        Ok(())
    }
}

const UARTS: [UartId; 2] = [UartId::Uart0, UartId::Uart1];

/// Before clk_peri changes.
pub(crate) fn flush_enabled() {
    for id in UARTS.into_iter().filter(|id| id.is_enabled()) {
        id.flush();
    }
}

/// After clk_peri changed from `from_hz` to `to_hz`: keeps the baud rate of
/// those that are on.
pub(crate) fn rescale_enabled(from_hz: u32, to_hz: u32) {
    for id in UARTS.into_iter().filter(|id| id.is_enabled()) {
        let regs = id.regs();
        let old = regs.ibrd().read().baud_divint() << 6 | regs.fbrd().read().baud_divfrac();
        let new = ((old as u64 * to_hz as u64 + from_hz as u64 / 2) / from_hz as u64) as u32;
        let new = new.clamp(1 << 6, 0xffff << 6);
        let cr = regs.cr().read();
        regs.cr().modify(|w| w.set_uarten(false));
        regs.ibrd().write(|w| w.set_baud_divint(new >> 6));
        regs.fbrd().write(|w| w.set_baud_divfrac(new & 0x3f));
        // The divider takes effect with this write.
        regs.lcr_h().modify(|_| {});
        regs.cr().write_value(cr);
    }
}

/// The integer part and the 64ths of `clock / (16 * baud_rate)`, if the
/// divider can be that.
fn divider(clock: u32, baud_rate: u32) -> Option<(u32, u32)> {
    let divider = (clock * 4 + baud_rate / 2).checked_div(baud_rate)?;
    (1 << 6..=0xffff << 6).contains(&divider).then_some((divider >> 6, divider & 0x3f))
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * UART0 and UART1, on any pins through the GPIO matrix, from the crystal.
 */

use core::fmt;

use devkit_core::claim::{Claim, Claims};
use devkit_core::hal::{self, Error};
use driver_espressif::uart::{self, BufferError};
pub use driver_espressif::uart::{BufferConfig, Errors};

use crate::gpio::{self, GPIO, Pin, Pull};
use crate::interrupt::{Interrupt, Source};
use crate::regs::PCR;

const XTAL_HZ: u32 = 40_000_000;
const SCLK_XTAL: u32 = 3;
const MAX_SCLK_DIVIDER: u32 = 256;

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
    /// `InvalidArgument` if there are no such pins, or the baud rate cannot be
    /// made.
    pub fn new(id: UartId, config: &Config) -> hal::Result<Self> {
        let divider = UartId::divider(config.baud_rate)?;
        let claim = CLAIMS.claim(id as usize)?;
        let mut tx = Pin::new(config.tx)?;
        let mut rx = Pin::new(config.rx)?;
        id.set_up(divider, config.baud_rate, config.loopback)?;

        let (tx_signal, rx_signal) = id.signals();
        rx.set_pull(Pull::Up);
        rx.connect_input(rx_signal);
        GPIO.set_level(config.tx, true);
        tx.connect_output(tx_signal);
        GPIO.set_output_enable(config.tx, true);
        Ok(Self { id, baud_rate: config.baud_rate, _tx: tx, _rx: rx, _claim: claim })
    }

    /// Splits it into halves with buffers, which may be used by different
    /// threads or futures. Once both are dropped, it stops, as a `Uart` does.
    /// What is in the transmit buffer by then is lost, so flush it before.
    /// The last one must be dropped in a thread, with interrupts on.
    pub fn buffered(self, config: &BufferConfig) -> Result<(UartTx, UartRx), BufferError> {
        // Not while it transmits.
        self.id.flush();
        let (uart, baud_rate, source) = (self.id.uart(), self.baud_rate, self.id.source());
        uart::buffered(uart, baud_rate, config, |handler, arg| {
            let interrupt = unsafe { Interrupt::new(source, None, handler, arg) }?;
            interrupt.enable();
            Ok::<_, devkit_core::claim::InUse>(Hold { _interrupt: interrupt, _uart: self })
        })
    }
}

impl Drop for Uart {
    fn drop(&mut self) {
        self.id.flush();
        PCR.uart_conf(self.id as usize).modify(|w| w.set_uart_clk_en(false));
    }
}

/// What the halves keep, dropped in this order.
pub struct Hold {
    _interrupt: Interrupt,
    _uart: Uart,
}

pub type UartTx = uart::UartTx<Hold>;
pub type UartRx = uart::UartRx<Hold>;

/// Transmits by polling, for consoles, without owning the UART: a `Uart` of
/// it, whoever has it, or `configure` has to have started it.
#[derive(Clone, Copy)]
pub enum UartId {
    Uart0,
    Uart1,
}

impl UartId {
    fn divider(baud_rate: u32) -> hal::Result<u32> {
        uart::Uart::clock_divider(XTAL_HZ, baud_rate).filter(|&d| d <= MAX_SCLK_DIVIDER).ok_or(Error::InvalidArgument)
    }

    /// Resets it, and starts it from the crystal divided by `divider`.
    fn set_up(self, divider: u32, baud_rate: u32, loopback: bool) -> hal::Result<()> {
        // The boot ROM may still be sending its messages.
        if PCR.uart_conf(self as usize).read().uart_clk_en() {
            self.flush();
        }
        PCR.uart_conf(self as usize).modify(|w| {
            w.set_uart_clk_en(true);
            w.set_uart_rst_en(true);
        });
        PCR.uart_conf(self as usize).modify(|w| w.set_uart_rst_en(false));
        PCR.uart_sclk_conf(self as usize).modify(|w| {
            w.set_uart_sclk_sel(SCLK_XTAL);
            w.set_uart_sclk_div_num(divider - 1);
            w.set_uart_sclk_div_a(0);
            w.set_uart_sclk_div_b(0);
            w.set_uart_sclk_en(true);
        });
        if !self.uart().configure(XTAL_HZ / divider, baud_rate, loopback) {
            return Err(Error::InvalidArgument);
        }
        Ok(())
    }

    /// Starts it, 8N1, transmitting on pin `tx`, without owning either: for
    /// consoles before anything owns them, as that of a bootloader. A `Uart`
    /// made later takes them over.
    pub fn configure(self, tx: usize, baud_rate: u32) -> hal::Result<()> {
        self.set_up(Self::divider(baud_rate)?, baud_rate, false)?;
        gpio::connect_output_unowned(tx, self.signals().0)
    }

    /// Whether it is clocked and out of reset.
    pub fn is_enabled(self) -> bool {
        let conf = PCR.uart_conf(self as usize).read();
        conf.uart_clk_en() && !conf.uart_rst_en() && PCR.uart_sclk_conf(self as usize).read().uart_sclk_en()
    }

    const fn uart(self) -> uart::Uart {
        match self {
            Self::Uart0 => unsafe { uart::Uart::new(0x6000_0000) },
            Self::Uart1 => unsafe { uart::Uart::new(0x6000_1000) },
        }
    }

    const fn signals(self) -> (u32, usize) {
        match self {
            Self::Uart0 => (6, 6),
            Self::Uart1 => (9, 9),
        }
    }

    const fn source(self) -> Source {
        match self {
            Self::Uart0 => Source::Uart0,
            Self::Uart1 => Source::Uart1,
        }
    }

    /// Waits for room in the FIFO, but not for the end of the transmission.
    pub fn write(self, bytes: &[u8]) {
        self.uart().write_polled(bytes);
    }

    /// Waits until everything is transmitted.
    pub fn flush(self) {
        self.uart().flush();
    }
}

impl fmt::Write for UartId {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write(s.as_bytes());
        Ok(())
    }
}

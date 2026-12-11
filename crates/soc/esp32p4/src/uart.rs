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
use crate::regs::HP_SYS_CLKRST;

const XTAL_HZ: u32 = 40_000_000;
const SCLK_XTAL: u32 = 0;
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
        self.id.stop();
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

    fn set_up(self, divider: u32, baud_rate: u32, loopback: bool) -> hal::Result<()> {
        // The boot ROM may still be sending its messages.
        if self.is_clocked() {
            self.flush();
        }
        self.start(divider);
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
        let reset = HP_SYS_CLKRST.hp_rst_en1().read();
        match self {
            Self::Uart0 => {
                self.is_clocked()
                    && HP_SYS_CLKRST.peri_clk_ctrl110().read().reg_uart0_clk_en()
                    && !reset.reg_rst_en_uart0_core()
            }
            Self::Uart1 => {
                self.is_clocked()
                    && HP_SYS_CLKRST.peri_clk_ctrl111().read().reg_uart1_clk_en()
                    && !reset.reg_rst_en_uart1_core()
            }
        }
    }

    const fn uart(self) -> uart::Uart {
        match self {
            Self::Uart0 => unsafe { uart::Uart::new(0x500c_a000) },
            Self::Uart1 => unsafe { uart::Uart::new(0x500c_b000) },
        }
    }

    const fn signals(self) -> (u32, usize) {
        match self {
            Self::Uart0 => (10, 10),
            Self::Uart1 => (13, 13),
        }
    }

    fn is_clocked(self) -> bool {
        let clocks = HP_SYS_CLKRST.soc_clk_ctrl2().read();
        match self {
            Self::Uart0 => clocks.reg_uart0_apb_clk_en(),
            Self::Uart1 => clocks.reg_uart1_apb_clk_en(),
        }
    }

    /// Clocks and resets it, from the crystal divided by `divider`.
    fn start(self, divider: u32) {
        match self {
            Self::Uart0 => {
                HP_SYS_CLKRST.soc_clk_ctrl1().modify(|w| w.set_reg_uart0_sys_clk_en(true));
                HP_SYS_CLKRST.soc_clk_ctrl2().modify(|w| w.set_reg_uart0_apb_clk_en(true));
                HP_SYS_CLKRST.hp_rst_en1().modify(|w| {
                    w.set_reg_rst_en_uart0_apb(true);
                    w.set_reg_rst_en_uart0_core(true);
                });
                HP_SYS_CLKRST.hp_rst_en1().modify(|w| {
                    w.set_reg_rst_en_uart0_apb(false);
                    w.set_reg_rst_en_uart0_core(false);
                });
                HP_SYS_CLKRST.peri_clk_ctrl111().modify(|w| {
                    w.set_reg_uart0_sclk_div_num(divider - 1);
                    w.set_reg_uart0_sclk_div_numerator(0);
                    w.set_reg_uart0_sclk_div_denominator(0);
                });
                HP_SYS_CLKRST.peri_clk_ctrl110().modify(|w| {
                    w.set_reg_uart0_clk_src_sel(SCLK_XTAL);
                    w.set_reg_uart0_clk_en(true);
                });
            }
            Self::Uart1 => {
                HP_SYS_CLKRST.soc_clk_ctrl1().modify(|w| w.set_reg_uart1_sys_clk_en(true));
                HP_SYS_CLKRST.soc_clk_ctrl2().modify(|w| w.set_reg_uart1_apb_clk_en(true));
                HP_SYS_CLKRST.hp_rst_en1().modify(|w| {
                    w.set_reg_rst_en_uart1_apb(true);
                    w.set_reg_rst_en_uart1_core(true);
                });
                HP_SYS_CLKRST.hp_rst_en1().modify(|w| {
                    w.set_reg_rst_en_uart1_apb(false);
                    w.set_reg_rst_en_uart1_core(false);
                });
                HP_SYS_CLKRST.peri_clk_ctrl112().modify(|w| {
                    w.set_reg_uart1_sclk_div_num(divider - 1);
                    w.set_reg_uart1_sclk_div_numerator(0);
                    w.set_reg_uart1_sclk_div_denominator(0);
                });
                HP_SYS_CLKRST.peri_clk_ctrl111().modify(|w| {
                    w.set_reg_uart1_clk_src_sel(SCLK_XTAL);
                    w.set_reg_uart1_clk_en(true);
                });
            }
        }
    }

    fn stop(self) {
        match self {
            Self::Uart0 => HP_SYS_CLKRST.peri_clk_ctrl110().modify(|w| w.set_reg_uart0_clk_en(false)),
            Self::Uart1 => HP_SYS_CLKRST.peri_clk_ctrl111().modify(|w| w.set_reg_uart1_clk_en(false)),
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

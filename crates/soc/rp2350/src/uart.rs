/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * UART0 and UART1, PL011s, from clk_peri.
 */

use core::fmt;

use devkit::claim::{Claim, Claims, InUse};
use devkit::hal::{self, Error};
use driver_arm::pl011;
pub use driver_arm::pl011::{BufferError, Errors, SerialPort};

use crate::clocks::{self, PERI_CLOCK_HZ};
use crate::gpio::{self, Function, Pin};
use crate::interrupt::{Interrupt, Irq};
use crate::regs::resets::Reset;
use crate::resets;

static CLAIMS: Claims = Claims::new();

pub struct Config {
    pub tx: usize,
    pub rx: usize,
    pub baud_rate: u32,
    /// Receives what is transmitted, instead of what is on the RX pin.
    pub loopback: bool,
}

pub struct BufferConfig {
    /// The size of the transmit buffer, in bytes.
    pub tx: usize,
    /// The size of the receive buffer, in bytes.
    pub rx: usize,
    /// The core that handles the interrupt, or the calling one if `None`.
    pub core: Option<u32>,
    /// The priority of the interrupt: 0, the highest, to 15.
    pub priority: u32,
}

impl Default for BufferConfig {
    fn default() -> Self {
        Self { tx: 256, rx: 256, core: None, priority: 1 }
    }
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
        let divider = pl011::Uart::divider(PERI_CLOCK_HZ, config.baud_rate).ok_or(Error::InvalidArgument)?;

        let claim = CLAIMS.claim(id as usize)?;
        let mut tx = Pin::new(config.tx)?;
        let mut rx = Pin::new(config.rx)?;

        id.start(divider, config.loopback);
        tx.set_function(Function::Uart);
        rx.set_function(Function::Uart);
        Ok(Self { id, baud_rate: config.baud_rate, _tx: tx, _rx: rx, _claim: claim })
    }

    /// Splits it into halves with buffers, which may be used by different
    /// threads or futures. Once both are dropped, it stops, as a `Uart` does.
    /// What is in the transmit buffer by then is lost, so flush it before.
    /// The last one must be dropped in a thread, with interrupts on.
    pub fn buffered(self, config: &BufferConfig) -> Result<(UartTx, UartRx), BufferError> {
        let (uart, baud_rate) = (self.id.uart(), self.baud_rate);
        let irq = match self.id {
            UartId::Uart0 => Irq::Uart0,
            UartId::Uart1 => Irq::Uart1,
        };
        let sizes = pl011::BufferConfig { tx: config.tx, rx: config.rx };
        pl011::buffered(uart, baud_rate, &sizes, |handler, arg| {
            let interrupt = unsafe { Interrupt::new(irq, config.core, handler, arg) }?;
            interrupt.set_priority(config.priority);
            interrupt.enable();
            Ok::<_, InUse>(Hold { _interrupt: interrupt, _uart: self })
        })
    }
}

impl Drop for Uart {
    fn drop(&mut self) {
        self.id.flush();
        resets::hold(|w| self.id.set_reset(w));
    }
}

/// What the halves keep, dropped in this order.
pub struct Hold {
    _interrupt: Interrupt,
    _uart: Uart,
}

pub type UartTx = pl011::UartTx<Hold>;
pub type UartRx = pl011::UartRx<Hold>;

/// Transmits by polling, for consoles, without owning the UART: a `Uart` of
/// it, whoever has it, or `configure` has to have started it.
#[derive(Clone, Copy)]
pub enum UartId {
    Uart0,
    Uart1,
}

impl UartId {
    const fn uart(self) -> pl011::Uart {
        match self {
            Self::Uart0 => unsafe { pl011::Uart::new(0x4007_0000) },
            Self::Uart1 => unsafe { pl011::Uart::new(0x4007_8000) },
        }
    }

    fn set_reset(self, w: &mut Reset) {
        match self {
            Self::Uart0 => w.set_uart0(true),
            Self::Uart1 => w.set_uart1(true),
        }
    }

    const fn tx_pins(self) -> [usize; 6] {
        match self {
            Self::Uart0 => [0, 12, 16, 28, 32, 44],
            Self::Uart1 => [4, 8, 20, 24, 36, 40],
        }
    }

    /// Resets it, and starts it with `divider` from `pl011::Uart::divider`.
    fn start(self, divider: (u32, u32), loopback: bool) {
        resets::cycle(|w| self.set_reset(w));
        self.uart().configure(divider, loopback);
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
        let divider = pl011::Uart::divider(clock, baud_rate).ok_or(Error::InvalidArgument)?;
        self.start(divider, false);
        gpio::set_function_unowned(tx, Function::Uart);
        Ok(())
    }

    /// Whether it is out of reset and on.
    pub fn is_enabled(self) -> bool {
        !resets::is_held(|w| self.set_reset(w)) && self.uart().is_on()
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
        id.uart().rescale(from_hz, to_hz);
    }
}

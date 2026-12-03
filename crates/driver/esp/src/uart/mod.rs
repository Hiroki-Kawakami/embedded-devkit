/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The UART, 8N1, without flow control.
 */

mod buffered;
#[rustfmt::skip]
pub mod regs;

pub use buffered::{BufferConfig, BufferError, Errors, Port, UartRx, UartTx, buffered};

pub const FIFO_LEN: u32 = 128;
const WORD_LENGTH_8: u32 = 3;
const STOP_BITS_1: u32 = 1;
/// Of the transmitter's state machine.
const TX_IDLE: u32 = 0;
const MAX_CLKDIV: u32 = 0xfff;

/// A UART's registers, which its owner has.
#[derive(Clone, Copy)]
pub struct Uart {
    regs: regs::Uart,
}

impl Uart {
    /// # Safety
    /// `address` must be that of a UART.
    pub const unsafe fn new(address: usize) -> Self {
        Self { regs: unsafe { regs::Uart::new(address) } }
    }

    pub fn regs(self) -> regs::Uart {
        self.regs
    }

    /// The smallest divider of the source clock that leaves the baud rate
    /// within reach.
    pub fn clock_divider(source_hz: u32, baud_rate: u32) -> Option<u32> {
        let divider = source_hz.div_ceil(MAX_CLKDIV.checked_mul(baud_rate)?);
        (divider > 0).then_some(divider)
    }

    /// Sets up 8N1 at `baud_rate`, from `clock_hz`, and empties the FIFOs.
    /// Returns false if the baud rate cannot be made from that clock.
    pub fn configure(self, clock_hz: u32, baud_rate: u32, loopback: bool) -> bool {
        let Some(div16) = (clock_hz as u64 * 16).checked_div(baud_rate as u64) else { return false };
        let integer = (div16 >> 4) as u32;
        if !(1..=MAX_CLKDIV).contains(&integer) {
            return false;
        }
        self.regs.int_ena().write(|_| {});
        self.regs.clkdiv_sync().write(|w| {
            w.set_clkdiv(integer);
            w.set_clkdiv_frag((div16 & 0xf) as u32);
        });
        self.regs.conf0_sync().write(|w| {
            w.set_bit_num(WORD_LENGTH_8);
            w.set_stop_bit_num(STOP_BITS_1);
            w.set_loopback(loopback);
        });
        self.update();
        self.reset_fifos();
        self.regs.int_clr().write(|w| w.0 = u32::MAX);
        true
    }

    fn reset_fifos(self) {
        self.regs.conf0_sync().modify(|w| {
            w.set_rxfifo_rst(true);
            w.set_txfifo_rst(true);
        });
        self.update();
        self.regs.conf0_sync().modify(|w| {
            w.set_rxfifo_rst(false);
            w.set_txfifo_rst(false);
        });
        self.update();
    }

    /// Makes what was written to the registers that end in `_sync` take
    /// effect in the UART's clock domain.
    pub fn update(self) {
        self.regs.reg_update().write(|w| w.set_reg_update(true));
        while self.regs.reg_update().read().reg_update() {}
    }

    pub fn tx_room(self) -> u32 {
        FIFO_LEN - self.regs.status().read().txfifo_cnt()
    }

    pub fn rx_len(self) -> u32 {
        self.regs.status().read().rxfifo_cnt()
    }

    /// Only if there is room.
    pub fn push(self, byte: u8) {
        self.regs.fifo().write(|w| w.set_rxfifo_rd_byte(byte.into()));
    }

    /// Only if there is a byte.
    pub fn pop(self) -> u8 {
        self.regs.fifo().read().rxfifo_rd_byte() as u8
    }

    /// Waits for room in the FIFO, but not for the end of the transmission.
    pub fn write_polled(self, bytes: &[u8]) {
        for &byte in bytes {
            while self.tx_room() == 0 {}
            self.push(byte);
        }
    }

    pub fn is_transmitting(self) -> bool {
        self.regs.status().read().txfifo_cnt() != 0 || self.regs.fsm_status().read().st_utx_out() != TX_IDLE
    }

    /// Waits until everything is transmitted.
    pub fn flush(self) {
        while self.is_transmitting() {}
    }
}

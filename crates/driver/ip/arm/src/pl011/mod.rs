/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The PL011 UART, 8N1, without flow control.
 */

mod buffered;
pub mod regs;

pub use buffered::{BufferConfig, BufferError, Errors, Port, SerialPort, UartRx, UartTx, buffered};

const WORD_LENGTH_8: u32 = 3;

/// A UART's registers, which its owner has.
#[derive(Clone, Copy)]
pub struct Uart {
    regs: regs::Uart,
}

impl Uart {
    /// # Safety
    /// `address` must be that of a PL011.
    pub const unsafe fn new(address: usize) -> Self {
        Self { regs: unsafe { regs::Uart::new(address) } }
    }

    pub fn regs(self) -> regs::Uart {
        self.regs
    }

    /// The integer part and the 64ths of `clock_hz / (16 * baud_rate)`, if the
    /// divider can be that.
    pub fn divider(clock_hz: u32, baud_rate: u32) -> Option<(u32, u32)> {
        let divider = (clock_hz * 4 + baud_rate / 2).checked_div(baud_rate)?;
        (1 << 6..=0xffff << 6).contains(&divider).then_some((divider >> 6, divider & 0x3f))
    }

    /// Starts it, 8N1 with the FIFOs, transmitting, with `divider` from
    /// `divider()`. It must be out of reset and off.
    pub fn configure(self, (integer, fraction): (u32, u32), loopback: bool) {
        self.regs.ibrd().write(|w| w.set_baud_divint(integer));
        self.regs.fbrd().write(|w| w.set_baud_divfrac(fraction));
        // The divider takes effect with this write.
        self.regs.lcr_h().write(|w| {
            w.set_wlen(WORD_LENGTH_8);
            w.set_fen(true);
        });
        self.regs.cr().write(|w| {
            w.set_uarten(true);
            w.set_txe(true);
            w.set_lbe(loopback);
        });
    }

    pub fn is_on(self) -> bool {
        self.regs.cr().read().uarten()
    }

    /// Keeps the baud rate after its clock changed from `from_hz` to `to_hz`.
    pub fn rescale(self, from_hz: u32, to_hz: u32) {
        let old = self.regs.ibrd().read().baud_divint() << 6 | self.regs.fbrd().read().baud_divfrac();
        let new = ((old as u64 * to_hz as u64 + from_hz as u64 / 2) / from_hz as u64) as u32;
        let new = new.clamp(1 << 6, 0xffff << 6);
        let cr = self.regs.cr().read();
        self.regs.cr().modify(|w| w.set_uarten(false));
        self.regs.ibrd().write(|w| w.set_baud_divint(new >> 6));
        self.regs.fbrd().write(|w| w.set_baud_divfrac(new & 0x3f));
        // The divider takes effect with this write.
        self.regs.lcr_h().modify(|_| {});
        self.regs.cr().write_value(cr);
    }

    /// Waits for room in the FIFO, but not for the end of the transmission.
    pub fn write_polled(self, bytes: &[u8]) {
        for &byte in bytes {
            while self.regs.fr().read().txff() {}
            self.regs.dr().write(|w| w.set_data(byte.into()));
        }
    }

    pub fn is_transmitting(self) -> bool {
        self.regs.fr().read().busy()
    }

    /// Waits until everything is transmitted.
    pub fn flush(self) {
        while self.is_transmitting() {}
    }
}

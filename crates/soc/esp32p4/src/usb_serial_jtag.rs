/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The serial port of the USB Serial/JTAG controller, on GPIO24 and GPIO25.
 */

use driver_espressif::usb_serial_jtag::{self as driver, SerialPort};

use crate::interrupt::{Interrupt, Source};

/// Writes and sends by polling, for consoles. Output is dropped while the host
/// does not read.
pub const PORT: SerialPort = unsafe { SerialPort::new(0x500d_2000) };

pub type BufferedTx = driver::BufferedTx<Interrupt>;

/// The port with a buffer of `size` bytes, which its interrupt empties. `None`
/// if there is no memory for it, or the interrupt is in use.
pub fn buffered(size: usize) -> Option<BufferedTx> {
    BufferedTx::new(PORT, size, |handler, arg| {
        let interrupt = unsafe { Interrupt::new(Source::UsbSerialJtag, None, handler, arg) }?;
        interrupt.enable();
        Ok::<_, devkit_core::claim::InUse>(interrupt)
    })
}

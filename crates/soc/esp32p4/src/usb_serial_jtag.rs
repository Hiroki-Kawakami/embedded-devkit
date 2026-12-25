/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The serial port of the USB Serial/JTAG controller, on GPIO24 and GPIO25.
 */

pub use driver_espressif::usb_serial_jtag::BufferConfig;
use driver_espressif::usb_serial_jtag::{self as driver, SerialPort};

use crate::interrupt::{Interrupt, Source};

/// Writes and sends by polling, for consoles. Output is dropped while the host
/// does not read.
pub const PORT: SerialPort = unsafe { SerialPort::new(0x500d_2000) };

pub type BufferedPort = driver::BufferedPort<Interrupt>;

/// The port with buffers, which its interrupt empties and fills. `None` if
/// there is no memory for them, or the interrupt is in use.
pub fn buffered(config: &BufferConfig) -> Option<BufferedPort> {
    BufferedPort::new(PORT, config, |handler, arg| {
        let interrupt = unsafe { Interrupt::new(Source::UsbSerialJtag, None, handler, arg) }?;
        interrupt.enable();
        Ok::<_, devkit::claim::InUse>(interrupt)
    })
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::fmt::{self, Arguments, Write};

use devkit::device::serial::Serial;
use devkit::sync::OnceLock;
#[cfg(generic_esp32p4_console = "uart0")]
use soc_esp32p4::uart::{BufferConfig, Config, Uart, UartId};
#[cfg(generic_esp32p4_console = "usb")]
use soc_esp32p4::usb_serial_jtag;

const BUFFER: usize = 1024;
#[cfg(generic_esp32p4_console = "uart0")]
const UART: UartId = UartId::Uart0;
#[cfg(generic_esp32p4_console = "uart0")]
const CONFIG: Config = Config { tx: 37, rx: 38, baud_rate: 115_200, loopback: false };

static SERIAL: OnceLock<Serial> = OnceLock::new();

#[cfg(generic_esp32p4_console = "uart0")]
pub(crate) fn init_bootloader() {
    if UART.configure(CONFIG.tx, CONFIG.baud_rate).is_ok() {
        devkit::log::set_output(write_polled);
    }
}

#[cfg(generic_esp32p4_console = "usb")]
pub(crate) fn init_bootloader() {
    devkit::log::set_output(write_polled);
}

/// Goes on with what the bootloader set up.
pub(crate) fn init_early() {
    #[cfg(generic_esp32p4_console = "uart0")]
    if !UART.is_enabled() {
        return;
    }
    devkit::log::set_output(write_polled);
}

fn write_polled(text: Arguments) {
    // Fails only if formatting an argument does.
    let _ = Polled.write_fmt(text);
}

struct Polled;

impl Write for Polled {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        #[cfg(generic_esp32p4_console = "uart0")]
        UART.write(s.as_bytes());
        #[cfg(generic_esp32p4_console = "usb")]
        usb_serial_jtag::PORT.write_polled(s.as_bytes());
        Ok(())
    }
}

/// Keeps the port for good. Panics if it is in use.
pub(crate) fn start() {
    #[cfg(generic_esp32p4_console = "uart0")]
    let serial = {
        // Nothing is received yet, so the receive buffer is as small as it can be.
        const BUFFERS: BufferConfig = BufferConfig { tx: BUFFER, rx: 1 };
        UART.flush();
        let (tx, rx) = Uart::new(UART, &CONFIG).unwrap().buffered(&BUFFERS).unwrap();
        core::mem::forget(rx);
        Serial::register(tx)
    };
    #[cfg(generic_esp32p4_console = "usb")]
    let serial = Serial::register(usb_serial_jtag::buffered(BUFFER).expect("the console's USB port is in use"));
    if SERIAL.set(serial).is_err() {
        panic!("the console was set up twice");
    }
    devkit::log::set_output(write);
}

fn write(text: Arguments) {
    if let Some(serial) = SERIAL.get() {
        serial.write_text(text);
    }
}

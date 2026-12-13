/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::fmt::Arguments;
#[cfg(generic_rp2040_console = "uart0")]
use core::fmt::Write;

use devkit::device::serial::Serial;
use devkit::sync::OnceLock;
#[cfg(generic_rp2040_console = "uart0")]
use soc_rp2040::uart::{BufferConfig, Config, Uart, UartId};

#[cfg(generic_rp2040_console = "uart0")]
const UART: UartId = UartId::Uart0;
#[cfg(generic_rp2040_console = "uart0")]
const CONFIG: Config = Config { tx: 0, rx: 1, baud_rate: 115_200, loopback: false };
/// Nothing is received yet, so the receive buffer is as small as it can be.
#[cfg(generic_rp2040_console = "uart0")]
const BUFFERS: BufferConfig = BufferConfig { tx: 1024, rx: 1, core: None, priority: 1 };

static SERIAL: OnceLock<Serial> = OnceLock::new();

pub(crate) fn init_bootloader() {
    #[cfg(generic_rp2040_console = "uart0")]
    if UART.configure(CONFIG.tx, CONFIG.baud_rate).is_ok() {
        devkit::log::set_output(write_polled);
    }
}

/// Goes on with what the bootloader set up.
pub(crate) fn init_early() {
    #[cfg(generic_rp2040_console = "uart0")]
    if UART.is_enabled() {
        devkit::log::set_output(write_polled);
    }
}

#[cfg(generic_rp2040_console = "uart0")]
fn write_polled(text: Arguments) {
    let mut uart = UART;
    // Fails only if formatting an argument does.
    let _ = uart.write_fmt(text);
}

/// Keeps the console's peripheral for good, with its interrupt on the calling
/// core. Panics if it is in use.
pub(crate) fn start() {
    #[cfg(generic_rp2040_console = "uart0")]
    {
        UART.flush();
        let (tx, rx) = Uart::new(UART, &CONFIG).unwrap().buffered(&BUFFERS).unwrap();
        core::mem::forget(rx);
        set(Serial::register(tx));
    }
    #[cfg(generic_rp2040_console = "usb")]
    {
        let mut device = crate::usb::device().expect("the console's USB controller is in use");
        crate::usb::add_console(&mut device).unwrap();
        // It runs for good.
        let _ = device.start(&usb_device::Config::default()).unwrap();
    }
}

/// Logs to `serial` from now on. Panics if the console was set already.
pub(crate) fn set(serial: Serial) {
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

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::fmt::{Arguments, Write};

use devkit_core::device::serial::Serial;
use devkit_core::sync::OnceLock;
use soc_rp2350::uart::{BufferConfig, Config, Uart, UartId};

const UART: UartId = UartId::Uart0;
const CONFIG: Config = Config { tx: 0, rx: 1, baud_rate: 115_200, loopback: false };
/// Nothing is received yet, so the receive buffer is as small as it can be.
const BUFFERS: BufferConfig = BufferConfig { tx: 1024, rx: 1, core: None, priority: 1 };

static SERIAL: OnceLock<Serial> = OnceLock::new();

pub(crate) fn init_bootloader() {
    if UART.configure(CONFIG.tx, CONFIG.baud_rate).is_ok() {
        devkit_log::set_output(write_polled);
    }
}

/// Goes on with what the bootloader set up.
pub(crate) fn init_early() {
    if UART.is_enabled() {
        devkit_log::set_output(write_polled);
    }
}

fn write_polled(text: Arguments) {
    let mut uart = UART;
    // Fails only if formatting an argument does.
    let _ = uart.write_fmt(text);
}

/// Keeps the UART for good, with its interrupt on the calling core. Panics if
/// it is in use.
pub(crate) fn start() {
    UART.flush();
    let (tx, rx) = Uart::new(UART, &CONFIG).unwrap().buffered(&BUFFERS).unwrap();
    core::mem::forget(rx);
    if SERIAL.set(Serial::register(tx)).is_err() {
        panic!("the console was set up twice");
    }
    devkit_log::set_output(write);
}

fn write(text: Arguments) {
    if let Some(serial) = SERIAL.get() {
        serial.write_text(text);
    }
}

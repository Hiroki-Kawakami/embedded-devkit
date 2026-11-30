/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::fmt::{Arguments, Write};

use soc_rp2040::uart::{Config, Uart, UartId};

const UART: UartId = UartId::Uart0;
const CONFIG: Config = Config { tx: 0, rx: 1, baud_rate: 115_200, loopback: false };

/// Keeps the UART for good. Panics if it is in use.
pub fn init() {
    core::mem::forget(Uart::new(UART, &CONFIG).unwrap());
}

/// Returns once the text is transmitted.
pub fn write(text: Arguments) {
    // Fails only if formatting an argument does.
    let _ = { UART }.write_fmt(text);
    UART.flush();
}

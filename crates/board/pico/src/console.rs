/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::fmt::{Arguments, Write};

use soc_rp2040::uart::{Config, Uart};

const UART: Uart = Uart::Uart0;
const CONFIG: Config = Config { tx: 0, rx: 1, baud_rate: 115_200 };

pub fn init() {
    UART.init(&CONFIG);
}

/// Returns once the text is transmitted.
pub fn write(text: Arguments) {
    // Fails only if formatting an argument does.
    let _ = { UART }.write_fmt(text);
    UART.flush();
}

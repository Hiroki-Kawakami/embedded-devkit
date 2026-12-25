/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use devkit::console;
use devkit::device::serial::Serial;
#[cfg(generic_esp32p4_console = "uart0")]
use soc_esp32p4::uart::{BufferConfig, Config, SerialPort, Uart, UartId};
#[cfg(generic_esp32p4_console = "usb")]
use soc_esp32p4::usb_serial_jtag::{self, BufferConfig};

const BUFFERS: BufferConfig = BufferConfig { tx: 1024, rx: 256 };
#[cfg(generic_esp32p4_console = "uart0")]
const UART: UartId = UartId::Uart0;
#[cfg(generic_esp32p4_console = "uart0")]
const CONFIG: Config = Config { tx: 37, rx: 38, baud_rate: 115_200, loopback: false };

pub(crate) fn init_bootloader() {
    #[cfg(generic_esp32p4_console = "uart0")]
    if UART.configure(CONFIG.tx, CONFIG.baud_rate).is_err() {
        return;
    }
    console::set_output(write_polled);
}

/// Goes on with what the bootloader set up.
pub(crate) fn init_early() {
    #[cfg(generic_esp32p4_console = "uart0")]
    if !UART.is_enabled() {
        return;
    }
    console::start_early(write_polled);
}

fn write_polled(bytes: &[u8]) -> bool {
    #[cfg(generic_esp32p4_console = "uart0")]
    UART.write(bytes);
    #[cfg(generic_esp32p4_console = "usb")]
    usb_serial_jtag::PORT.write_polled(bytes);
    true
}

/// Keeps the port for good. Panics if it is in use.
pub(crate) fn start() {
    #[cfg(generic_esp32p4_console = "uart0")]
    let port = {
        UART.flush();
        let (tx, rx) = Uart::new(UART, &CONFIG).unwrap().buffered(&BUFFERS).unwrap();
        SerialPort::new(tx, rx)
    };
    #[cfg(generic_esp32p4_console = "usb")]
    let port = usb_serial_jtag::buffered(&BUFFERS).expect("the console's USB port is in use");
    console::start(Serial::register(port));
}

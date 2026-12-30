/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

#[cfg(generic_rp2350_console = "uart0")]
use devkit::device::serial::Serial;
#[cfg(generic_rp2350_console = "usb")]
use devkit::device::usb::UsbPort;
#[cfg(generic_rp2350_console = "usb")]
use devkit_usb::device::Device;
#[cfg(generic_rp2350_console = "uart0")]
use soc_rp2350::uart::{BufferConfig, Config, SerialPort, Uart, UartId};

#[cfg(generic_rp2350_console = "uart0")]
const UART: UartId = UartId::Uart0;
#[cfg(generic_rp2350_console = "uart0")]
const CONFIG: Config = Config { tx: 0, rx: 1, baud_rate: 115_200, loopback: false };
#[cfg(generic_rp2350_console = "uart0")]
const BUFFERS: BufferConfig = BufferConfig { tx: 1024, rx: 256, core: None, priority: 1 };

pub(crate) fn init_bootloader() {
    #[cfg(generic_rp2350_console = "uart0")]
    if UART.configure(CONFIG.tx, CONFIG.baud_rate).is_ok() {
        devkit::console::set_output(write_polled);
    }
}

/// Goes on with what the bootloader set up.
pub(crate) fn init_early() {
    #[cfg(generic_rp2350_console = "uart0")]
    if UART.is_enabled() {
        devkit::console::start_early(write_polled);
    }
}

#[cfg(generic_rp2350_console = "uart0")]
fn write_polled(bytes: &[u8]) -> bool {
    UART.write(bytes);
    true
}

/// Keeps the console's peripheral for good, with its interrupt on the calling
/// core. Panics if it is in use.
pub(crate) fn start() {
    #[cfg(generic_rp2350_console = "uart0")]
    {
        UART.flush();
        let (tx, rx) = Uart::new(UART, &CONFIG).unwrap().buffered(&BUFFERS).unwrap();
        devkit::console::start(Serial::register(SerialPort::new(tx, rx)));
    }
    #[cfg(generic_rp2350_console = "usb")]
    {
        let port = UsbPort::first().unwrap().device().expect("the console's USB port cannot be used");
        let mut device = Device::new(port);
        crate::usb::add_console(&mut device).unwrap();
        // It runs for good.
        let _ = device.start().unwrap();
    }
}

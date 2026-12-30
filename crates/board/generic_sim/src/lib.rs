/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The virtual SoC with its flash and a USB port, and nothing else: the base of
 * the boards that run in the simulator.
 */

#![no_std]

extern crate alloc;

mod usb;

use devkit::device::serial::Serial;
use soc_sim::console::{self, Console};

/// Called by `devkit::entry!` first, before the soc's `init`.
pub fn init_early() {
    devkit::console::start_early(console::write);
}

/// Awaited by `devkit::entry!` once the device thread runs, before the
/// application's `main`: moves the console to a serial device, and registers the
/// USB port.
pub async fn init() {
    devkit::console::start(Serial::register(Console::new().unwrap()));
    usb::register();
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The virtual SoC with its flash, and nothing else: the base of the boards that
 * run in the simulator.
 */

#![no_std]

use core::fmt::Arguments;

use devkit::device::serial::Serial;
use devkit::sync::OnceLock;
use soc_sim::console::{self, Console};

static SERIAL: OnceLock<Serial> = OnceLock::new();

/// Called by `devkit::entry!` first, before the soc's `init`.
pub fn init_early() {
    devkit::log::set_output(console::write);
}

/// Awaited by `devkit::entry!` once the device thread runs, before the
/// application's `main`: moves the console to a serial device.
pub async fn init() {
    if SERIAL.set(Serial::register(Console)).is_err() {
        panic!("the console was set up twice");
    }
    devkit::log::set_output(write);
}

fn write(text: Arguments) {
    if let Some(serial) = SERIAL.get() {
        serial.write_text(text);
    }
}

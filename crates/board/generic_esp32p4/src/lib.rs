/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * An ESP32-P4 with its flash and crystal, and nothing else: the base of the
 * boards with one.
 */

#![no_std]

extern crate alloc;

mod console;
pub mod usb;

/// Called by the bootloader after the soc's `init_bootloader`.
pub fn init_bootloader() {
    console::init_bootloader();
}

/// Called by `devkit::entry!` first, before the soc's `init`.
pub fn init_early() {
    console::init_early();
}

/// Awaited by `devkit::entry!` once the device thread runs, before the
/// application's `main`: moves the console to a serial device, and registers the
/// USB ports.
pub async fn init() {
    console::start();
    usb::register();
}

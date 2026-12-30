/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * An RP2350 with its flash and crystal, and nothing else: the base of the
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
/// application's `main`: registers the USB port, and moves the console to a
/// serial device, which may be on it.
pub async fn init() {
    usb::register();
    console::start();
}

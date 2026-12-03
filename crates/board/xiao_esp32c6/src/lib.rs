/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Seeed Studio XIAO ESP32C6.
 */

#![no_std]

mod console;

/// Called by `devkit::entry!` after the soc's `init`, before the application's
/// `main`.
pub fn init() {
    console::init();
    devkit_log::set_output(console::write);
}

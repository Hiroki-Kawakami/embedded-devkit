/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * ESP32-C6.
 */

#![no_std]

extern crate alloc;

mod clocks;
pub mod flash;
pub mod gpio;
pub mod i2c;
pub mod interrupt;
mod platform;
pub mod regs;
mod rom;
mod time;
pub mod uart;
pub mod usb_serial_jtag;
pub mod wdt;

/// Where things are in memory on the target, and its integer config items.
pub mod config {
    include!(concat!(env!("OUT_DIR"), "/config.rs"));
}

/// Called by `devkit::entry!` before the application's `main`.
pub fn init() {
    wdt::disable_all();
    interrupt::init();
    clocks::init();
    time::init();
    platform::init_heap();
    // No source is routed yet. The kernel expects them on, as they are after
    // a reset on other archs.
    unsafe { arch_rv32imac::interrupt::turn_on() };
}

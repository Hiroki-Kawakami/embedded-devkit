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
pub mod ledc;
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

/// Called first by the bootloader: the default clocks, and time.
pub fn init_bootloader() {
    clocks::init_defaults();
    time::init();
}

/// Called by the bootloader once its console is set up: the memories that
/// need it, of which there are none.
pub fn init_bootloader_memories() {}

/// Called by `devkit::entry!` first, before any code that runs from RAM.
pub fn init_early() {}

/// Called by `devkit::entry!` before the application's `main`.
pub fn init() {
    wdt::disable_all();
    interrupt::init();
    clocks::init();
    time::init();
    platform::init_heap();
    // The boot ROM's loader starts it without the bootloader, which sets up the
    // flash.
    #[cfg(devkit_boot_mode = "lrun")]
    unsafe {
        flash::attach();
        if !flash::map(config::FLASH.len()) {
            panic!("cannot map the flash");
        }
    }
    // No source is routed yet. The kernel expects them on, as they are after
    // a reset on other archs.
    unsafe { arch_rv32imac::interrupt::turn_on() };
    flash::init();
}

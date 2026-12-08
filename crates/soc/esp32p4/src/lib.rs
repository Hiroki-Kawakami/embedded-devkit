/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * ESP32-P4.
 */

#![no_std]

extern crate alloc;

mod cores;
pub mod flash;
pub mod gpio;
pub mod i2c;
pub mod interrupt;
mod platform;
pub mod regs;
mod rom;
mod sync;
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
    // `Reset` has copied code to SRAM.
    flash::sync_code();
    wdt::disable_all();
    interrupt::init();
    time::init();
    platform::init_heap();
    // The boot ROM's loader starts the bootloader without setting up the flash.
    #[cfg(devkit_boot_mode = "lrun")]
    unsafe {
        flash::attach();
        if !flash::map(config::FLASH.len()) {
            panic!("cannot map the flash");
        }
    }
    // No source is routed yet. The kernel expects them on, as they are after
    // a reset on other archs.
    unsafe { arch_rv32imafc::interrupt::turn_on() };
    flash::init();
}

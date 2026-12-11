/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * ESP32-P4.
 */

#![no_std]

extern crate alloc;

mod cache;
mod clocks;
mod cores;
mod dw_gdma;
pub mod flash;
pub mod gpio;
pub mod i2c;
pub mod interrupt;
pub mod ldo;
pub mod ledc;
pub mod mipi_dsi;
#[cfg(devkit_psram_type = "ap-hex")]
mod mpll;
mod platform;
#[cfg(devkit_psram_type = "ap-hex")]
mod psram;
mod regi2c;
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

/// Called first by the bootloader: the L2 cache, time, and the clocks.
pub fn init_bootloader() {
    // The bootloader runs from SRAM below what this frees, and has not used the
    // flash yet.
    unsafe { flash::shrink_l2_cache() };
    time::init();
    clocks::init();
}

/// Called by the bootloader once its console is set up: the memories that
/// need it, at their default clocks.
pub fn init_bootloader_memories() {
    #[cfg(devkit_psram_type = "ap-hex")]
    psram::init_bootloader();
}

/// Called by `devkit::entry!` first, before any code that runs from RAM.
pub fn init_early() {
    // `Reset` has copied code to SRAM.
    flash::sync_code();
}

/// Called by `devkit::entry!` before the application's `main`.
pub fn init() {
    wdt::disable_all();
    interrupt::init();
    time::init();
    clocks::init();
    platform::init_heap();
    // The boot ROM's loader starts the bootloader without setting up the flash.
    #[cfg(devkit_boot_mode = "lrun")]
    unsafe {
        flash::attach();
        if !flash::map(config::FLASH.len()) {
            panic!("cannot map the flash");
        }
    }
    #[cfg(devkit_psram_type = "ap-hex")]
    psram::init();
    // No source is routed yet. The kernel expects them on, as they are after
    // a reset on other archs.
    unsafe { arch_rv32imafc::interrupt::turn_on() };
    flash::init();
}

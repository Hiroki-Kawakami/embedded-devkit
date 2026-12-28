/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * RP2040.
 */

#![no_std]

extern crate alloc;

pub mod clocks;
mod cores;
mod divider;
pub mod flash;
pub mod gpio;
pub mod i2c;
pub mod interrupt;
pub mod pio;
mod platform;
pub mod reboot;
pub mod regs;
mod resets;
mod rng;
mod sync;
mod time;
pub mod uart;
pub mod usb;

pub use driver_raspberrypi::AliasBits;

/// Called first by the bootloader: the default clocks, and time.
pub fn init_bootloader() {
    clocks::init_defaults();
    time::init();
}

/// Called by `devkit::entry!` first, before any code that runs from RAM.
pub fn init_early() {}

/// Called by `devkit::entry!` before the application's `main`.
pub fn init() {
    if interrupt::runs_from_flash() {
        arch::interrupt::move_vectors_to_ram();
    }
    sync::init();
    clocks::init();
    time::init();
    platform::init_heap();
    rng::init();
    flash::init();
}

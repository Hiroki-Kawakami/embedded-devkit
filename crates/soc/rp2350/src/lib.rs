/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * RP2350, with its Cortex-M33s in the Secure state.
 */

#![no_std]

extern crate alloc;

pub mod clocks;
mod cores;
pub mod flash;
pub mod gpio;
pub mod i2c;
pub mod interrupt;
mod platform;
pub mod regs;
mod resets;
mod sync;
mod time;
pub mod uart;

pub use driver_raspberrypi::AliasBits;

/// Where things are in memory on the target, and its integer config items.
pub mod config {
    include!(concat!(env!("OUT_DIR"), "/config.rs"));
}

arch_armv8m::interrupts!(interrupt::COUNT);

/// Called first by the bootloader: the default clocks, and time.
pub fn init_bootloader() {
    clocks::init_defaults();
    time::init();
}

/// Called by `devkit::entry!` first, before any code that runs from RAM.
pub fn init_early() {
    sync::init_core();
}

/// Called by `devkit::entry!` before the application's `main`.
pub fn init() {
    if interrupt::runs_from_flash() {
        interrupt::move_vectors_to_ram();
    }
    clocks::init();
    time::init();
    platform::init_heap();
    flash::init();
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * RP2040.
 */

#![no_std]
#![feature(allocator_ext)]

extern crate alloc;

mod atomic;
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

pub use atomic::AtomicBits;

/// Where things are in memory on the target, and its integer config items.
pub mod config {
    include!(concat!(env!("OUT_DIR"), "/config.rs"));
}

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
        arch_armv6m::interrupt::move_vectors_to_ram();
    }
    sync::init();
    clocks::init();
    time::init();
    platform::init_heap();
    flash::init();
}

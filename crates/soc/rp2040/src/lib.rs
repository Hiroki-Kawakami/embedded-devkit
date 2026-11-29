/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * RP2040.
 */

#![no_std]

mod atomic;
pub mod clocks;
pub mod gpio;
pub mod interrupt;
pub mod regs;
mod resets;
mod sync;
pub mod uart;

pub use atomic::AtomicBits;

/// Where things are in memory on the target, and its integer config items.
pub mod config {
    include!(concat!(env!("OUT_DIR"), "/config.rs"));
}

/// Called by `devkit::entry!` before the application's `main`.
pub fn init() {
    sync::init();
    clocks::init();
}

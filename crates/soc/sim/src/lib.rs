/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The virtual SoC that tools/devkit_simulator runs.
 */

#![no_std]

extern crate alloc;

pub mod blitter;
pub mod console;
mod cores;
pub mod flash;
pub mod interrupt;
mod platform;
mod pmp;
#[allow(dead_code)]
pub mod protocol;
mod regs;
mod rng;
mod sync;
pub mod system;
mod time;

/// Called by `devkit::entry!` first, before any code that runs from RAM.
pub fn init_early() {
    // `Reset` has copied code to RAM.
    unsafe { core::arch::asm!("fence.i", options(nostack, preserves_flags)) };
}

/// Called by `devkit::entry!` before the application's `main`.
pub fn init() {
    platform::init_heap();
    rng::init();
    // Nothing is enabled yet. The kernel expects them on, as they are after a
    // reset on other archs.
    unsafe { arch::interrupt::turn_on() };
    flash::init();
}

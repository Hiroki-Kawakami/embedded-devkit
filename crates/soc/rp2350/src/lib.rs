/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * RP2350, with its Cortex-M33s in the Secure state, or its Hazard3s in machine
 * mode.
 */

#![no_std]

extern crate alloc;

pub mod clocks;
mod cores;
pub mod flash;
pub mod gpio;
pub mod i2c;
pub mod interrupt;
#[cfg(devkit_arch = "armv8m")]
mod nvic;
pub mod pio;
mod platform;
#[cfg(devkit_arch = "rv32imac")]
mod pmp;
pub mod reboot;
pub mod regs;
mod resets;
mod rng;
mod sync;
mod time;
pub mod uart;
pub mod usb;
#[cfg(devkit_arch = "rv32imac")]
mod xh3irq;

pub use driver_raspberrypi::AliasBits;

#[cfg(devkit_arch = "armv8m")]
arch::interrupts!(interrupt::COUNT);

/// The number of this chip, from the OTP memory.
pub fn chip_id() -> u64 {
    // Of 16 bits in each row, two of which make a word.
    let word = |row| u64::from(regs::OTP_DATA.chipid(row).read().0);
    word(0) | word(2) << 32
}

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
    #[cfg(devkit_arch = "armv8m")]
    if interrupt::runs_from_flash() {
        interrupt::move_vectors_to_ram();
    }
    // No interrupt is enabled yet. The kernel expects them on, as the
    // Cortex-M33s have them after a reset.
    #[cfg(devkit_arch = "rv32imac")]
    unsafe {
        arch::interrupt::turn_on()
    };
    clocks::init();
    time::init();
    platform::init_heap();
    rng::init();
    flash::init();
}

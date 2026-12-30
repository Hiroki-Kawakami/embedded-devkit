/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * ESP32-P4.
 */

#![no_std]

extern crate alloc;

mod ahb_gdma;
mod apll;
mod cache;
mod clocks;
mod cores;
mod dma2d;
mod dw_gdma;
pub mod flash;
pub mod gpio;
pub mod i2c;
pub mod i2s;
pub mod interrupt;
pub mod jpeg;
pub mod ldo;
pub mod ledc;
pub mod mipi_dsi;
#[cfg(esp32p4_psram_type = "ap-hex")]
mod mpll;
mod pie;
mod platform;
pub mod ppa;
#[cfg(esp32p4_psram_type = "ap-hex")]
mod psram;
mod pvt;
mod regi2c;
pub mod regs;
mod rng;
mod rom;
pub mod sdmmc;
mod supply;
mod sync;
mod time;
pub mod uart;
pub mod usb;
pub mod usb_serial_jtag;
pub mod wdt;

/// The MAC address of the chip, from its eFuses.
pub fn mac_address() -> [u8; 6] {
    let low = regs::EFUSE.rd_mac_sys_0().read().mac_0();
    let high = regs::EFUSE.rd_mac_sys_1().read().mac_1();
    let [_, _, a, b, c, d, e, f] = (u64::from(high) << 32 | u64::from(low)).to_be_bytes();
    [a, b, c, d, e, f]
}

/// Called first by the bootloader: the USB PHYs, the L2 cache, time, the supply
/// of the cores, and the clocks, also of the flash.
pub fn init_bootloader() {
    // A USB device before the reset may still have the console's PHY.
    usb::restore_phys();
    // The bootloader runs from SRAM below what this frees, and has not used the
    // flash yet.
    unsafe { flash::shrink_l2_cache() };
    time::init();
    supply::init();
    clocks::init();
    unsafe { flash::speed_up() };
}

/// Called by the bootloader once its console is set up: the memories that
/// need it, at their default clocks.
pub fn init_bootloader_memories() {
    #[cfg(esp32p4_psram_type = "ap-hex")]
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
    supply::init();
    clocks::init();
    pvt::init();
    platform::init_heap();
    rng::init();
    // The boot ROM's loader starts the bootloader without setting up the flash.
    #[cfg(esp32p4_sets_up_flash)]
    unsafe {
        flash::attach();
        flash::speed_up();
        if !flash::map(devkit_config::target::FLASH.len()) {
            panic!("cannot map the flash");
        }
    }
    #[cfg(esp32p4_psram_type = "ap-hex")]
    psram::init();
    // No source is routed yet. The kernel expects them on, as they are after
    // a reset on other archs.
    unsafe { arch::interrupt::turn_on() };
    flash::init();
}

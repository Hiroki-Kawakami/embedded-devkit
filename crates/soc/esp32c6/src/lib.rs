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
pub mod modem;
mod phy;
mod platform;
mod pmu;
pub mod regs;
mod rom;
mod time;
pub mod uart;
pub mod usb_serial_jtag;
pub mod wdt;
pub mod wifi;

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

/// The filters of the access permission management let only masters in its
/// trusted mode through, which after a reset is the CPU alone: DMA, such as
/// that of the radio, reads and writes nothing until they are off.
fn open_memory_to_masters() {
    regs::HP_APM.func_ctrl().write_value(regs::hp_apm::FuncCtrl(0));
    regs::LP_APM0.func_ctrl().write_value(regs::lp_apm0::FuncCtrl(0));
    regs::LP_APM.func_ctrl().write_value(regs::lp_apm::FuncCtrl(0));
}

/// Called by `devkit::entry!` before the application's `main`.
pub fn init() {
    wdt::disable_all();
    open_memory_to_masters();
    interrupt::init();
    clocks::ungate_analog_i2c();
    pmu::init();
    clocks::init();
    time::init();
    platform::init_heap();
    devkit::random::set_source(modem::fill_random);
    // The boot ROM's loader starts it without the bootloader, which sets up the
    // flash.
    #[cfg(devkit_boot_mode = "lrun")]
    unsafe {
        flash::attach();
        if !flash::map(devkit_config::target::FLASH.len()) {
            panic!("cannot map the flash");
        }
    }
    // No source is routed yet. The kernel expects them on, as they are after
    // a reset on other archs.
    unsafe { arch::interrupt::turn_on() };
    flash::init();
}

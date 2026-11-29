/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * RP2040 bootloader. boot2 starts it in SRAM.
 */

#![no_std]
#![no_main]

mod boot2;
mod flash;

use core::ptr::with_exposed_provenance;

use devkit::soc::config;
use devkit_boot::{Error, Layout, Segment, Soc};

devkit::raw_entry!(main);

/// Why the application was not started, for a debugger to read.
#[unsafe(no_mangle)]
static mut BOOT_ERROR: u32 = 0;

struct Rp2040;

impl Soc for Rp2040 {
    unsafe fn read(&mut self, offset: usize, dst: *mut u8, len: usize) {
        let src = with_exposed_provenance::<u8>(config::APP_FLASH.start + offset);
        unsafe { dst.copy_from_nonoverlapping(src, len) };
    }

    // All of the flash is mapped, at fixed addresses.
    fn map(&mut self, segment: &Segment) -> bool {
        segment.address as usize == config::APP_FLASH.start + segment.offset as usize
    }
}

fn main() -> ! {
    flash::init();
    let layout = Layout { xip: config::XIP, ram: config::RAM, bootloader: config::BOOTLOADER_SRAM };
    match unsafe { devkit_boot::load(&mut Rp2040, &layout) } {
        Ok(entry) => {
            let entry: extern "C" fn() -> ! = unsafe { core::mem::transmute(entry) };
            entry()
        }
        Err(error) => fail(error),
    }
}

fn fail(error: Error) -> ! {
    unsafe { (&raw mut BOOT_ERROR).write_volatile(error as u32) };
    loop {
        core::hint::spin_loop();
    }
}

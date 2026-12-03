/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * ESP32-C6 bootloader. The boot ROM loads it to SRAM.
 */

#![no_std]
#![no_main]

use core::ptr::with_exposed_provenance;

use devkit::soc::{config, flash, wdt};
use devkit_boot::{Error, Layout, Segment, Soc};

devkit::raw_entry!(main);

/// Why the application was not started, for a debugger to read.
#[unsafe(no_mangle)]
static mut BOOT_ERROR: u32 = 0;

struct Esp32c6;

impl Soc for Esp32c6 {
    unsafe fn read(&mut self, offset: usize, dst: *mut u8, len: usize) {
        let src = with_exposed_provenance::<u8>(config::APP_FLASH.start + offset);
        unsafe { dst.copy_from_nonoverlapping(src, len) };
    }

    // `main` maps all of the flash, each page at its own offset.
    fn map(&mut self, segment: &Segment) -> bool {
        segment.address as usize == config::APP_FLASH.start + segment.offset as usize
    }
}

fn main() -> ! {
    wdt::disable_all();
    if !unsafe { flash::map(config::APP_FLASH.end - flash::XIP_BASE) } {
        fail(Error::Map);
    }
    let layout = Layout { xip: config::XIP, ram: config::RAM, bootloader: config::BOOTLOADER_SRAM };
    match unsafe { devkit_boot::load(&mut Esp32c6, &layout) } {
        Ok(entry) => {
            // fence.i, which the assembler only takes with Zifencei: what was
            // copied may be code.
            unsafe { core::arch::asm!("fence", ".insn i 0x0f, 1, x0, x0, 0") };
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

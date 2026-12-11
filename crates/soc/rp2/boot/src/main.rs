/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Bootloader of Raspberry Pi's SoCs. The RP2040's boot2, or the RP2350's boot
 * ROM, starts it in SRAM.
 */

#![no_std]
#![no_main]

#[cfg(devkit_soc = "rp2040")]
mod boot2;

use core::ptr::with_exposed_provenance;

use devkit::partition::{Kind, Table};
use devkit::soc::config;
use devkit_boot::{Error, Layout, Segment, Soc};

devkit::raw_entry!(main);

/// Why the application was not started, for a debugger to read.
#[unsafe(no_mangle)]
static mut BOOT_ERROR: u32 = 0;

struct Rp2 {
    /// Where the application's partition is mapped.
    app: usize,
}

impl Soc for Rp2 {
    unsafe fn read(&mut self, offset: usize, dst: *mut u8, len: usize) {
        let src = with_exposed_provenance::<u8>(self.app + offset);
        unsafe { dst.copy_from_nonoverlapping(src, len) };
    }

    // All of the flash is mapped, at fixed addresses.
    fn map(&mut self, segment: &Segment) -> bool {
        segment.address as usize == self.app + segment.offset as usize
    }
}

fn main() -> ! {
    devkit::soc::init_bootloader();
    devkit::board::init_bootloader();
    if let Some(entry) = devkit_boot::preloaded() {
        start(entry);
    }
    #[cfg(devkit_soc = "rp2040")]
    devkit::soc::flash::init_fast_reads();
    let app = Table::stored().and_then(|table| table.iter().find(|p| p.kind() == Kind::App));
    let Some(app) = app else { fail(Error::PartitionTable) };
    let mut soc = Rp2 { app: config::FLASH.start + app.offset() };
    let layout = Layout { xip: config::XIP, ram: config::RAM, bootloader: config::BOOTLOADER_SRAM };
    match unsafe { devkit_boot::load(&mut soc, &layout) } {
        Ok(entry) => start(entry),
        Err(error) => fail(error),
    }
}

fn start(entry: usize) -> ! {
    let entry: extern "C" fn() -> ! = unsafe { core::mem::transmute(entry) };
    entry()
}

fn fail(error: Error) -> ! {
    devkit::error!("cannot start the application: {error:?}");
    unsafe { (&raw mut BOOT_ERROR).write_volatile(error as u32) };
    loop {
        core::hint::spin_loop();
    }
}

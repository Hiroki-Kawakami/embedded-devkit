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
use devkit_boot::{Error, Layout, Segment, Soc};
use devkit_config::target;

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
    soc::init_bootloader();
    board::init_bootloader();
    if let Some(entry) = devkit_boot::preloaded() {
        start(entry);
    }
    #[cfg(devkit_soc = "rp2040")]
    soc::flash::init_fast_reads();
    let app = Table::stored().and_then(|table| table.iter().find(|p| p.kind() == Kind::App));
    let Some(app) = app else { fail(Error::PartitionTable) };
    let mut soc = Rp2 { app: target::FLASH.start + app.offset() };
    let layout = Layout { xip: target::XIP, ram: target::RAM, bootloader: target::layout::ram::BOOTLOADER };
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
    devkit::console::write_text(format_args!("ERROR {}: cannot start the application: {error:?}\n", module_path!()));
    unsafe { (&raw mut BOOT_ERROR).write_volatile(error as u32) };
    loop {
        core::hint::spin_loop();
    }
}

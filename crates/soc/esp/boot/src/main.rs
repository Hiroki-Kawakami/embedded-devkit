/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Bootloader of Espressif's SoCs. The boot ROM loads it to SRAM.
 */

#![no_std]
#![no_main]

use core::ptr::with_exposed_provenance;

use devkit::partition::{Kind, Table};
use devkit_boot::{Error, Layout, Segment, Soc};
use devkit_config::target;
use soc::{flash, wdt};

devkit::raw_entry!(main);

/// Why the application was not started, for a debugger to read.
#[unsafe(no_mangle)]
static mut BOOT_ERROR: u32 = 0;

struct Esp {
    /// Where the application's partition is mapped.
    app: usize,
}

impl Soc for Esp {
    unsafe fn read(&mut self, offset: usize, dst: *mut u8, len: usize) {
        let src = with_exposed_provenance::<u8>(self.app + offset);
        unsafe { dst.copy_from_nonoverlapping(src, len) };
    }

    // `main` maps all of the flash, each page at its own offset.
    fn map(&mut self, segment: &Segment) -> bool {
        segment.address as usize == self.app + segment.offset as usize
    }
}

fn main() -> ! {
    wdt::disable_all();
    soc::init_bootloader();
    board::init_bootloader();
    soc::init_bootloader_memories();
    if let Some(entry) = devkit_boot::preloaded() {
        start(entry);
    }
    if !unsafe { flash::map(target::FLASH.len()) } {
        fail(Error::Map);
    }
    let app = Table::stored().and_then(|table| table.iter().find(|p| p.kind() == Kind::App));
    let Some(app) = app else { fail(Error::PartitionTable) };
    let mut soc = Esp { app: target::FLASH.start + app.offset() };
    let layout = Layout { xip: target::XIP, ram: target::RAM, bootloader: target::layout::ram::BOOTLOADER };
    match unsafe { devkit_boot::load(&mut soc, &layout) } {
        Ok(entry) => start(entry),
        Err(error) => fail(error),
    }
}

fn start(entry: usize) -> ! {
    flash::sync_code();
    // fence.i, which the assembler only takes with Zifencei: what was copied
    // may be code.
    unsafe { core::arch::asm!("fence", ".insn i 0x0f, 1, x0, x0, 0") };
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

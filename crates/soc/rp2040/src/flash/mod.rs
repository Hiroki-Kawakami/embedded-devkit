/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The flash: read in place, and erased and written with the boot ROM's
 * functions (RP2040 datasheet, 2.8.3).
 */

use core::ptr::with_exposed_provenance;

use devkit_core::hal::flash::{self, Flash, MappedFlash, SharedFlash};
use devkit_core::hal::{Error, Result};
use devkit_core::partition::{Kind, Table};
use devkit_core::platform::without_flash;

use crate::config;
use crate::interrupt::runs_from_flash;

#[cfg(devkit_flash_type = "generic")]
mod generic;
#[cfg(devkit_flash_type = "w25q")]
mod w25q;

#[cfg(devkit_flash_type = "generic")]
pub use generic::init_fast_reads;
#[cfg(devkit_flash_type = "w25q")]
pub use w25q::init_fast_reads;

const SECTOR_SIZE: usize = 0x1000;
const PAGE_SIZE: usize = 0x100;
/// What `flash_range_erase` may erase at once, with its command.
const BLOCK_SIZE: u32 = 0x1_0000;
const BLOCK_ERASE: u32 = 0xd8;

fn rom_function(code: [u8; 2]) -> u32 {
    unsafe {
        let table = with_exposed_provenance::<u16>(0x14).read_volatile();
        let lookup = with_exposed_provenance::<u16>(0x18).read_volatile();
        let lookup: extern "C" fn(*const u16, u32) -> u32 = core::mem::transmute(lookup as usize);
        lookup(with_exposed_provenance(table as usize), u16::from_le_bytes(code) as u32)
    }
}

/// The boot ROM's functions for one erase or write, and the arguments of that.
#[repr(C)]
struct Operation {
    connect_internal_flash: u32,
    flash_exit_xip: u32,
    operation: u32,
    flash_flush_cache: u32,
    flash_enter_cmd_xip: u32,
    args: [u32; 4],
}

unsafe extern "C" {
    fn devkit_rp2040_flash_operation(operation: *const Operation);
}

// In assembly, as debug builds would call helpers in flash even from Rust in
// RAM. It ends with `devkit_rp2040_fast_reads` of the flash type.
core::arch::global_asm!(
    ".section .code.ram.devkit_rp2040_flash_operation, \"ax\"",
    ".global devkit_rp2040_flash_operation",
    ".thumb_func",
    "devkit_rp2040_flash_operation:",
    "push {{r4, r5, r6, lr}}",
    "mov r4, r0",
    "ldr r5, [r4, #0]",
    "blx r5",
    "ldr r5, [r4, #4]",
    "blx r5",
    "ldr r0, [r4, #20]",
    "ldr r1, [r4, #24]",
    "ldr r2, [r4, #28]",
    "ldr r3, [r4, #32]",
    "ldr r5, [r4, #8]",
    "blx r5",
    "ldr r5, [r4, #12]",
    "blx r5",
    "ldr r5, [r4, #16]",
    "blx r5",
    "bl devkit_rp2040_fast_reads",
    "pop {{r4, r5, r6, pc}}",
);

/// The flash the program boots from, at `config::FLASH`.
struct XipFlash;

impl XipFlash {
    /// Runs `function` of the boot ROM with the flash out of XIP, then sets up
    /// fast reads in place again.
    fn run(&self, function: [u8; 2], args: [u32; 4]) {
        let operation = Operation {
            connect_internal_flash: rom_function(*b"IF"),
            flash_exit_xip: rom_function(*b"EX"),
            operation: rom_function(function),
            flash_flush_cache: rom_function(*b"FC"),
            flash_enter_cmd_xip: rom_function(*b"CX"),
            args,
        };
        without_flash(|| unsafe { devkit_rp2040_flash_operation(&operation) });
    }
}

impl Flash for XipFlash {
    fn size(&self) -> usize {
        config::FLASH.len()
    }

    fn erase_size(&self) -> usize {
        SECTOR_SIZE
    }

    fn page_size(&self) -> usize {
        PAGE_SIZE
    }

    async fn read(&self, offset: usize, buf: &mut [u8]) -> Result<()> {
        let src = with_exposed_provenance::<u8>(config::FLASH.start + offset);
        unsafe { buf.as_mut_ptr().copy_from_nonoverlapping(src, buf.len()) };
        Ok(())
    }

    async fn program(&self, offset: usize, data: &[u8]) -> Result<()> {
        if config::XIP.iter().any(|xip| xip.contains(&data.as_ptr().addr())) {
            return Err(Error::InvalidArgument);
        }
        self.run(*b"RP", [offset as u32, data.as_ptr().addr() as u32, data.len() as u32, 0]);
        Ok(())
    }

    async fn erase(&self, offset: usize) -> Result<()> {
        self.run(*b"RE", [offset as u32, SECTOR_SIZE as u32, BLOCK_SIZE, BLOCK_ERASE]);
        Ok(())
    }
}

impl MappedFlash for XipFlash {
    fn map(&self, offset: usize, _len: usize) -> Result<*const u8> {
        Ok(with_exposed_provenance(config::FLASH.start + offset))
    }

    fn unmap(&self, _offset: usize, _len: usize) {}
}

/// Makes the flash the boot flash. With code in place, the partition it runs
/// from is kept from being written.
pub(crate) fn init() {
    let mut shared = SharedFlash::mapped(XipFlash);
    if runs_from_flash() {
        let here = (init as fn() as usize).wrapping_sub(config::FLASH.start);
        let running = Table::stored().and_then(|table| {
            table.iter().find(|p| p.kind() == Kind::App && (p.offset()..p.offset() + p.size()).contains(&here))
        });
        if let Some(app) = running {
            shared = shared.keep(app.offset()..app.offset() + app.size());
        }
    }
    flash::set_boot(shared);
}

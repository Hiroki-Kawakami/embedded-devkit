/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The flash: read in place, in the mode the boot ROM found, and erased and
 * written with the boot ROM's functions (RP2350 datasheet, chapter 5).
 */

use core::ptr::with_exposed_provenance;

use devkit_core::hal::flash::{self, Flash, MappedFlash, SharedFlash};
use devkit_core::hal::{Error, Result};
use devkit_core::partition::{Kind, Table};
use devkit_core::platform::without_flash;

use crate::config;
use crate::interrupt::runs_from_flash;

const SECTOR_SIZE: usize = 0x1000;
const PAGE_SIZE: usize = 0x100;
/// What `flash_range_erase` may erase at once, with its command.
const BLOCK_SIZE: u32 = 0x1_0000;
const BLOCK_ERASE: u32 = 0xd8;

/// Where the boot ROM has the address of the function that looks up the others
/// for this arch, and how it is asked for those.
#[cfg(devkit_arch = "armv8m")]
const ROM_TABLE_LOOKUP: (usize, u32) = (0x16, 0x4);
#[cfg(devkit_arch = "rv32imac")]
const ROM_TABLE_LOOKUP: (usize, u32) = (0x7dfa, 0x1);
/// Where the boot ROM leaves the function that sets up the reads it found, in
/// the instructions of the arch it booted.
const BOOT_RAM_XIP_SETUP: usize = 0x400e_0000;
const XIP_SETUP_WORDS: usize = 64;
/// The Thumb bit of the addresses of functions, on Arm.
const CODE_ADDRESS: u32 = if cfg!(devkit_arch = "armv8m") { 1 } else { 0 };

fn rom_function(code: [u8; 2]) -> u32 {
    let (address, flags) = ROM_TABLE_LOOKUP;
    unsafe {
        let lookup = with_exposed_provenance::<u16>(address).read_volatile();
        let lookup: extern "C" fn(u32, u32) -> u32 = core::mem::transmute(lookup as usize);
        lookup(u16::from_le_bytes(code) as u32, flags)
    }
}

/// A copy in SRAM, as boot RAM cannot be executed. Empty if the boot ROM did
/// not boot from the flash.
static mut XIP_SETUP: [u32; XIP_SETUP_WORDS] = [0; XIP_SETUP_WORDS];

/// The function that sets up reads in place again.
fn xip_setup() -> u32 {
    let copy = &raw const XIP_SETUP;
    if unsafe { (*copy)[0] } == 0 {
        return rom_function(*b"CX");
    }
    copy.addr() as u32 | CODE_ADDRESS
}

/// The boot ROM's functions for one erase or write, and the arguments of that.
#[repr(C)]
struct Operation {
    connect_internal_flash: u32,
    flash_exit_xip: u32,
    operation: u32,
    flash_flush_cache: u32,
    xip_setup: u32,
    args: [u32; 4],
}

unsafe extern "C" {
    fn devkit_rp2350_flash_operation(operation: *const Operation);
}

// In assembly, as debug builds would call helpers in flash even from Rust in
// RAM.
#[cfg(devkit_arch = "armv8m")]
core::arch::global_asm!(
    ".section .code.ram.devkit_rp2350_flash_operation, \"ax\"",
    ".global devkit_rp2350_flash_operation",
    ".thumb_func",
    "devkit_rp2350_flash_operation:",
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
    "pop {{r4, r5, r6, pc}}",
);

#[cfg(devkit_arch = "rv32imac")]
core::arch::global_asm!(
    ".section .code.ram.devkit_rp2350_flash_operation, \"ax\"",
    ".global devkit_rp2350_flash_operation",
    "devkit_rp2350_flash_operation:",
    "addi sp, sp, -16",
    "sw ra, 12(sp)",
    "sw s0, 8(sp)",
    "mv s0, a0",
    "lw t0, 0(s0)",
    "jalr t0",
    "lw t0, 4(s0)",
    "jalr t0",
    "lw a0, 20(s0)",
    "lw a1, 24(s0)",
    "lw a2, 28(s0)",
    "lw a3, 32(s0)",
    "lw t0, 8(s0)",
    "jalr t0",
    "lw t0, 12(s0)",
    "jalr t0",
    "lw t0, 16(s0)",
    "jalr t0",
    "lw s0, 8(sp)",
    "lw ra, 12(sp)",
    "addi sp, sp, 16",
    "ret",
);

/// The flash the program boots from, at `config::FLASH`.
struct XipFlash;

impl XipFlash {
    /// Runs `function` of the boot ROM with the flash out of XIP, then sets up
    /// reads in place again.
    fn run(&self, function: [u8; 2], args: [u32; 4]) {
        let operation = Operation {
            connect_internal_flash: rom_function(*b"IF"),
            flash_exit_xip: rom_function(*b"EX"),
            operation: rom_function(function),
            flash_flush_cache: rom_function(*b"FC"),
            xip_setup: xip_setup(),
            args,
        };
        without_flash(|| unsafe { devkit_rp2350_flash_operation(&operation) });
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
    unsafe {
        let src = with_exposed_provenance::<u32>(BOOT_RAM_XIP_SETUP);
        let dst = (&raw mut XIP_SETUP).cast::<u32>();
        for i in 0..XIP_SETUP_WORDS {
            dst.add(i).write(src.add(i).read_volatile());
        }
    }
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

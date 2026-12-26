/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The flash: read in place, and erased and written with the boot ROM's
 * functions (RP2040 datasheet, 2.8.3).
 */

use core::ptr::with_exposed_provenance;

use devkit::hal::flash::{self, Flash, MappedFlash, SharedFlash};
use devkit::hal::{Error, Result};
use devkit::partition::{Kind, Table};
use devkit::platform::without_flash;
use devkit_config::target;
use driver_synopsys::dw_apb_ssi::Ssi;

use crate::interrupt::runs_from_flash;

#[cfg(rp2040_flash_type = "generic")]
mod generic;
#[cfg(rp2040_flash_type = "w25q")]
mod w25q;

#[cfg(rp2040_flash_type = "generic")]
pub use generic::init_fast_reads;
#[cfg(rp2040_flash_type = "w25q")]
pub use w25q::init_fast_reads;

const SECTOR_SIZE: usize = 0x1000;
const PAGE_SIZE: usize = 0x100;
/// What `flash_range_erase` may erase at once, with its command.
const BLOCK_SIZE: u32 = 0x1_0000;
const BLOCK_ERASE: u32 = 0xd8;

const SSI: driver_synopsys::dw_apb_ssi::regs::Ssi = unsafe { Ssi::new(0x1800_0000) }.regs();
const SR_RFNE_BIT: u32 = 3;

pub(crate) fn rom_function(code: [u8; 2]) -> u32 {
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

const READ_UNIQUE_ID: u32 = 0x4b;
/// The command, 4 bytes without a meaning, and the ID. All of it fits into the
/// FIFOs, so the flash stays selected.
const UNIQUE_ID_TRANSFER: usize = 1 + 4 + 8;

unsafe extern "C" {
    fn devkit_rp2040_read_unique_id(received: *mut [u8; UNIQUE_ID_TRANSFER]);
}

core::arch::global_asm!(
    ".section .code.ram.devkit_rp2040_read_unique_id, \"ax\"",
    ".global devkit_rp2040_read_unique_id",
    ".thumb_func",
    "devkit_rp2040_read_unique_id:",
    "ldr r3, ={ssi}",
    "movs r1, #{command}",
    "str r1, [r3, #{dr0}]",
    "movs r1, #0",
    "movs r2, #{length} - 1",
    "1:",
    "str r1, [r3, #{dr0}]",
    "subs r2, #1",
    "bne 1b",
    "2:",
    "ldr r1, [r3, #{sr}]",
    "lsrs r1, #{not_empty} + 1",
    "bcc 2b",
    "ldr r1, [r3, #{dr0}]",
    "strb r1, [r0, r2]",
    "adds r2, #1",
    "cmp r2, #{length}",
    "bne 2b",
    "bx lr",
    ".ltorg",
    ssi = const SSI.ctrlr0().address(),
    command = const READ_UNIQUE_ID,
    length = const UNIQUE_ID_TRANSFER,
    dr0 = const SSI.dr0().address() - SSI.ctrlr0().address(),
    sr = const SSI.sr().address() - SSI.ctrlr0().address(),
    not_empty = const SR_RFNE_BIT,
);

/// The number of the flash chip, which stands for that of the RP2040, as that
/// has none. Reads in place stop meanwhile, as for a write.
pub fn unique_id() -> u64 {
    let mut received = [0u8; UNIQUE_ID_TRANSFER];
    let read = devkit_rp2040_read_unique_id as unsafe extern "C" fn(_) as usize as u32;
    XipFlash.run(read, [(&raw mut received).expose_provenance() as u32, 0, 0, 0]);
    received[5..].iter().fold(0, |id, &byte| id << 8 | u64::from(byte))
}

/// The flash the program boots from, at `target::FLASH`.
struct XipFlash;

impl XipFlash {
    /// Runs `function`, of the boot ROM or in RAM, with the flash out of XIP,
    /// then sets up fast reads in place again.
    fn run(&self, function: u32, args: [u32; 4]) {
        let operation = Operation {
            connect_internal_flash: rom_function(*b"IF"),
            flash_exit_xip: rom_function(*b"EX"),
            operation: function,
            flash_flush_cache: rom_function(*b"FC"),
            flash_enter_cmd_xip: rom_function(*b"CX"),
            args,
        };
        without_flash(|| unsafe { devkit_rp2040_flash_operation(&operation) });
    }
}

impl Flash for XipFlash {
    fn size(&self) -> usize {
        target::FLASH.len()
    }

    fn erase_size(&self) -> usize {
        SECTOR_SIZE
    }

    fn page_size(&self) -> usize {
        PAGE_SIZE
    }

    async fn read(&self, offset: usize, buf: &mut [u8]) -> Result<()> {
        let src = with_exposed_provenance::<u8>(target::FLASH.start + offset);
        unsafe { buf.as_mut_ptr().copy_from_nonoverlapping(src, buf.len()) };
        Ok(())
    }

    async fn program(&self, offset: usize, data: &[u8]) -> Result<()> {
        if target::XIP.iter().any(|xip| xip.contains(&data.as_ptr().addr())) {
            return Err(Error::InvalidArgument);
        }
        self.run(rom_function(*b"RP"), [offset as u32, data.as_ptr().addr() as u32, data.len() as u32, 0]);
        Ok(())
    }

    async fn erase(&self, offset: usize) -> Result<()> {
        self.run(rom_function(*b"RE"), [offset as u32, SECTOR_SIZE as u32, BLOCK_SIZE, BLOCK_ERASE]);
        Ok(())
    }
}

impl MappedFlash for XipFlash {
    fn map(&self, offset: usize, _len: usize) -> Result<*const u8> {
        Ok(with_exposed_provenance(target::FLASH.start + offset))
    }

    fn unmap(&self, _offset: usize, _len: usize) {}
}

/// Makes the flash the boot flash. With code in place, the partition it runs
/// from is kept from being written.
pub(crate) fn init() {
    let mut shared = SharedFlash::mapped(XipFlash);
    if runs_from_flash() {
        let here = (init as fn() as usize).wrapping_sub(target::FLASH.start);
        let running = Table::stored().and_then(|table| {
            table.iter().find(|p| p.kind() == Kind::App && (p.offset()..p.offset() + p.size()).contains(&here))
        });
        if let Some(app) = running {
            shared = shared.keep(app.offset()..app.offset() + app.size());
        }
    }
    flash::set_boot(shared);
}

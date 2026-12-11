/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The boot flash, read where the SoC maps it, and erased and written with the
 * boot ROM's functions.
 */

use core::mem::offset_of;
use core::ops::Range;
use core::ptr::with_exposed_provenance;
use core::sync::atomic::{AtomicBool, Ordering};

use devkit_core::hal::flash::{self, Flash, MappedFlash, SharedFlash};
use devkit_core::hal::{Error, Result};
use devkit_core::partition::{Kind, Table};
use devkit_core::platform::without_flash;

const SECTOR_SIZE: usize = 0x1000;
const PAGE_SIZE: usize = 0x100;
const BLOCK_SIZE: u32 = 0x1_0000;

/// Addresses in the boot ROM.
pub struct Rom {
    /// Stops the caches that read the flash, and returns what `cache_resume`
    /// takes to start them again.
    pub cache_suspend: u32,
    pub cache_resume: u32,
    pub cache_invalidate_addr: u32,
    /// The caches that `cache_invalidate_addr` takes as its first argument, on
    /// SoCs whose function has it.
    pub cache_map: Option<u32>,
    pub spiflash_unlock: u32,
    pub spiflash_erase_sector: u32,
    pub spiflash_write: u32,
    pub spiflash_config_param: u32,
    /// Where the boot ROM keeps a pointer to the parameters of its flash
    /// functions, starting with the flash's ID.
    pub spiflash_data: usize,
}

/// The boot flash of a SoC.
pub struct Config {
    /// Where all of the flash is mapped, each byte at its own offset.
    pub flash: Range<usize>,
    /// The memories that run code from the flash.
    pub xip: &'static [Range<usize>],
    pub rom: Rom,
}

#[repr(C)]
struct Operation {
    erase: u32,
    offset: u32,
    data: u32,
    len: u32,
    unlock: u32,
    result: u32,
    flash: u32,
    /// 0 if `cache_invalidate_addr` takes no caches.
    cache_map: u32,
    cache_suspend: u32,
    cache_resume: u32,
    cache_invalidate_addr: u32,
    spiflash_unlock: u32,
    spiflash_erase_sector: u32,
    spiflash_write: u32,
}

unsafe extern "C" {
    fn devkit_esp_flash_operation(operation: *mut Operation);
}

// In assembly, as debug builds would call helpers in flash even from Rust in
// RAM. The caches are suspended while the boot ROM's functions use the flash.
core::arch::global_asm!(
    ".section .code.ram.devkit_esp_flash_operation, \"ax\"",
    ".globl devkit_esp_flash_operation",
    ".p2align 2",
    "devkit_esp_flash_operation:",
    "addi sp, sp, -16",
    "sw ra, 12(sp)",
    "sw s0, 8(sp)",
    "sw s1, 4(sp)",
    "mv s0, a0",
    "lw t0, {cache_suspend}(s0)",
    "jalr ra, 0(t0)",
    "mv s1, a0",
    "lw t1, {unlock}(s0)",
    "beqz t1, 1f",
    "lw t0, {spiflash_unlock}(s0)",
    "jalr ra, 0(t0)",
    "bnez a0, 3f",
    "1:",
    "lw t1, {erase}(s0)",
    "lw a0, {offset}(s0)",
    "beqz t1, 2f",
    "srli a0, a0, 12",
    "lw t0, {spiflash_erase_sector}(s0)",
    "jalr ra, 0(t0)",
    "j 3f",
    "2:",
    "lw a1, {data}(s0)",
    "lw a2, {len}(s0)",
    "lw t0, {spiflash_write}(s0)",
    "jalr ra, 0(t0)",
    "3:",
    "sw a0, {result}(s0)",
    "lw t1, {flash}(s0)",
    "lw t2, {offset}(s0)",
    "add t1, t1, t2",
    "lw t2, {len}(s0)",
    "lw a0, {cache_map}(s0)",
    "beqz a0, 4f",
    "mv a1, t1",
    "mv a2, t2",
    "j 5f",
    "4:",
    "mv a0, t1",
    "mv a1, t2",
    "5:",
    "lw t0, {cache_invalidate_addr}(s0)",
    "jalr ra, 0(t0)",
    "mv a0, s1",
    "lw t0, {cache_resume}(s0)",
    "jalr ra, 0(t0)",
    "lw ra, 12(sp)",
    "lw s0, 8(sp)",
    "lw s1, 4(sp)",
    "addi sp, sp, 16",
    "ret",
    erase = const offset_of!(Operation, erase),
    offset = const offset_of!(Operation, offset),
    data = const offset_of!(Operation, data),
    len = const offset_of!(Operation, len),
    unlock = const offset_of!(Operation, unlock),
    result = const offset_of!(Operation, result),
    flash = const offset_of!(Operation, flash),
    cache_map = const offset_of!(Operation, cache_map),
    cache_suspend = const offset_of!(Operation, cache_suspend),
    cache_resume = const offset_of!(Operation, cache_resume),
    cache_invalidate_addr = const offset_of!(Operation, cache_invalidate_addr),
    spiflash_unlock = const offset_of!(Operation, spiflash_unlock),
    spiflash_erase_sector = const offset_of!(Operation, spiflash_erase_sector),
    spiflash_write = const offset_of!(Operation, spiflash_write),
);

struct XipFlash {
    config: &'static Config,
    /// Whether its protection has been cleared, which the first operation does.
    unlocked: AtomicBool,
}

impl XipFlash {
    fn run(&self, erase: bool, offset: usize, data: usize, len: usize) -> Result<()> {
        let rom = &self.config.rom;
        let unlock = !self.unlocked.load(Ordering::Relaxed);
        let mut operation = Operation {
            erase: erase as u32,
            offset: offset as u32,
            data: data as u32,
            len: len as u32,
            unlock: unlock as u32,
            result: 0,
            flash: self.config.flash.start as u32,
            cache_map: rom.cache_map.unwrap_or(0),
            cache_suspend: rom.cache_suspend,
            cache_resume: rom.cache_resume,
            cache_invalidate_addr: rom.cache_invalidate_addr,
            spiflash_unlock: rom.spiflash_unlock,
            spiflash_erase_sector: rom.spiflash_erase_sector,
            spiflash_write: rom.spiflash_write,
        };
        without_flash(|| unsafe { devkit_esp_flash_operation(&mut operation) });
        if operation.result != 0 {
            devkit_log::error!("the boot ROM's flash function failed with {}", operation.result);
            return Err(Error::Bus);
        }
        self.unlocked.store(true, Ordering::Relaxed);
        Ok(())
    }
}

impl Flash for XipFlash {
    fn size(&self) -> usize {
        self.config.flash.len()
    }

    fn erase_size(&self) -> usize {
        SECTOR_SIZE
    }

    fn page_size(&self) -> usize {
        PAGE_SIZE
    }

    async fn read(&self, offset: usize, buf: &mut [u8]) -> Result<()> {
        let src = with_exposed_provenance::<u8>(self.config.flash.start + offset);
        unsafe { buf.as_mut_ptr().copy_from_nonoverlapping(src, buf.len()) };
        Ok(())
    }

    async fn program(&self, offset: usize, data: &[u8]) -> Result<()> {
        if self.config.xip.iter().any(|xip| xip.contains(&data.as_ptr().addr())) || data.as_ptr().addr() % 4 != 0 {
            return Err(Error::InvalidArgument);
        }
        self.run(false, offset, data.as_ptr().addr(), data.len())
    }

    async fn erase(&self, offset: usize) -> Result<()> {
        self.run(true, offset, 0, SECTOR_SIZE)
    }
}

impl MappedFlash for XipFlash {
    fn map(&self, offset: usize, _len: usize) -> Result<*const u8> {
        Ok(with_exposed_provenance(self.config.flash.start + offset))
    }

    fn unmap(&self, _offset: usize, _len: usize) {}
}

/// Makes the flash of `config`, which has to be mapped, the boot flash. If the
/// program runs from it, the partition it runs from is kept from being written.
pub fn init(config: &'static Config, runs_from_flash: bool) {
    // The boot ROM's functions reject offsets beyond the size they were told,
    // which need not be the flash's.
    unsafe {
        let config_param: unsafe extern "C" fn(u32, u32, u32, u32, u32, u32) -> u32 =
            core::mem::transmute(config.rom.spiflash_config_param as usize);
        let data = with_exposed_provenance::<*const u32>(config.rom.spiflash_data).read_volatile();
        let id = data.read_volatile();
        config_param(id, config.flash.len() as u32, BLOCK_SIZE, SECTOR_SIZE as u32, PAGE_SIZE as u32, 0xffff);
    }
    let mut shared = SharedFlash::mapped(XipFlash { config, unlocked: AtomicBool::new(false) });
    if runs_from_flash {
        let here = (init as fn(&'static Config, bool) as usize).wrapping_sub(config.flash.start);
        let running = Table::stored().and_then(|table| {
            table.iter().find(|p| p.kind() == Kind::App && (p.offset()..p.offset() + p.size()).contains(&here))
        });
        if let Some(app) = running {
            shared = shared.keep(app.offset()..app.offset() + app.size());
        }
    }
    flash::set_boot(shared);
}

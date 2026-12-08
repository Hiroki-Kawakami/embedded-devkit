/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The flash: mapped to the address space through the MMU and the L2 cache, and
 * erased and written with the boot ROM's functions.
 */

use core::ptr::with_exposed_provenance;
use core::sync::atomic::{AtomicBool, Ordering};

use devkit_core::hal::flash::{self, Flash, MappedFlash, SharedFlash};
use devkit_core::hal::{Error, Result};
use devkit_core::partition::{Kind, Table};
use devkit_core::platform::without_flash;

use crate::config;
use crate::interrupt::runs_from_flash;
use crate::rom;

/// Where the MMU maps the flash, for both code and data.
pub const XIP_BASE: usize = 0x4000_0000;
pub const MMU_PAGE_SIZE: usize = 0x1_0000;
const MMU_PAGES: usize = 1024;
const L2_CACHE_128K: u32 = 9;
const L2_CACHE_WAYS: u32 = 8;
const L2_CACHE_LINE_64B: u32 = 3;
/// The caches that hold what is read from the flash.
const FLASH_CACHES: u32 = rom::CACHE_MAP_ALL;

/// Makes the L2 cache 128 KB, from the 256 KB it has after a reset, which frees
/// the SRAM below its end at `0x4ffc0000` down to `0x4ffa0000`.
///
/// # Safety
/// Nothing may use the flash, or that SRAM, meanwhile.
pub unsafe fn shrink_l2_cache() {
    unsafe {
        rom::Cache_Set_L2_Cache_Mode(L2_CACHE_128K, L2_CACHE_WAYS, L2_CACHE_LINE_64B);
        rom::Cache_Invalidate_All(rom::CACHE_MAP_L2_CACHE);
    }
}

/// Makes code that was written to SRAM visible to the cores: SRAM goes through
/// the L1 data cache, which writes back, and the instruction caches of the
/// cores do not see what it has not written back yet.
pub fn sync_code() {
    unsafe {
        rom::Cache_WriteBack_All(rom::CACHE_MAP_L1_DCACHE);
        rom::Cache_Invalidate_All(rom::CACHE_MAP_L1_ICACHE_0 | rom::CACHE_MAP_L1_ICACHE_1);
    }
}

/// Sets up the SPI flash for slow reads. The boot ROM does it when it boots
/// from the flash, but not when its loader starts a program in SRAM.
///
/// # Safety
/// Nothing may run from or read the flash meanwhile.
pub unsafe fn attach() {
    unsafe { rom::esp_rom_spiflash_attach(0, false) };
}

/// Maps the first `len` bytes of the flash at `XIP_BASE`, the same offset in
/// both, and unmaps the rest.
///
/// # Safety
/// Nothing may run from or read the mapped flash meanwhile.
pub unsafe fn map(len: usize) -> bool {
    let pages = len.div_ceil(MMU_PAGE_SIZE);
    if pages > MMU_PAGES {
        return false;
    }
    unsafe {
        let autoload = rom::Cache_Disable_L2_Cache();
        rom::Cache_FLASH_MMU_Init();
        let result = rom::Cache_FLASH_MMU_Set(0, XIP_BASE as u32, 0, 64, pages as u32, 0);
        // Not all of the L1 caches, which also hold SRAM that is not written
        // back yet.
        rom::Cache_Invalidate_Addr(FLASH_CACHES, XIP_BASE as u32, (pages * MMU_PAGE_SIZE) as u32);
        rom::Cache_Enable_L2_Cache(autoload);
        result == 0
    }
}

const SECTOR_SIZE: usize = 0x1000;
const PAGE_SIZE: usize = 0x100;
const BLOCK_SIZE: u32 = 0x1_0000;

#[repr(C)]
struct Operation {
    erase: u32,
    offset: u32,
    data: u32,
    len: u32,
    unlock: u32,
    result: u32,
}

unsafe extern "C" {
    fn devkit_esp32p4_flash_operation(operation: *mut Operation);
}

// In assembly, as debug builds would call helpers in flash even from Rust in
// RAM. The L2 cache is suspended while the boot ROM's functions use the flash.
core::arch::global_asm!(
    ".section .code.ram.devkit_esp32p4_flash_operation, \"ax\"",
    ".globl devkit_esp32p4_flash_operation",
    ".p2align 2",
    "devkit_esp32p4_flash_operation:",
    "addi sp, sp, -16",
    "sw ra, 12(sp)",
    "sw s0, 8(sp)",
    "sw s1, 4(sp)",
    "mv s0, a0",
    "li t0, {suspend}",
    "jalr ra, 0(t0)",
    "mv s1, a0",
    "lw t1, 16(s0)",
    "beqz t1, 1f",
    "li t0, {unlock}",
    "jalr ra, 0(t0)",
    "bnez a0, 3f",
    "1:",
    "lw t1, 0(s0)",
    "lw a0, 4(s0)",
    "beqz t1, 2f",
    "srli a0, a0, 12",
    "li t0, {erase}",
    "jalr ra, 0(t0)",
    "j 3f",
    "2:",
    "lw a1, 8(s0)",
    "lw a2, 12(s0)",
    "li t0, {write}",
    "jalr ra, 0(t0)",
    "3:",
    "sw a0, 20(s0)",
    "li a0, {caches}",
    "li a1, {xip_base}",
    "lw t1, 4(s0)",
    "add a1, a1, t1",
    "lw a2, 12(s0)",
    "li t0, {invalidate}",
    "jalr ra, 0(t0)",
    "mv a0, s1",
    "li t0, {resume}",
    "jalr ra, 0(t0)",
    "lw ra, 12(sp)",
    "lw s0, 8(sp)",
    "lw s1, 4(sp)",
    "addi sp, sp, 16",
    "ret",
    suspend = const rom::CACHE_SUSPEND_L2_CACHE,
    resume = const rom::CACHE_RESUME_L2_CACHE,
    invalidate = const rom::CACHE_INVALIDATE_ADDR,
    caches = const FLASH_CACHES,
    unlock = const rom::ESP_ROM_SPIFLASH_UNLOCK,
    erase = const rom::ESP_ROM_SPIFLASH_ERASE_SECTOR,
    write = const rom::ESP_ROM_SPIFLASH_WRITE,
    xip_base = const XIP_BASE,
);

/// The flash the program boots from, at `config::FLASH`.
struct XipFlash {
    /// Whether its protection has been cleared, which the first operation does.
    unlocked: AtomicBool,
}

impl XipFlash {
    fn run(&self, erase: bool, offset: usize, data: usize, len: usize) -> Result<()> {
        let unlock = !self.unlocked.load(Ordering::Relaxed);
        let mut operation =
            Operation { erase: erase as u32, offset: offset as u32, data: data as u32, len: len as u32, unlock: unlock as u32, result: 0 };
        without_flash(|| unsafe { devkit_esp32p4_flash_operation(&mut operation) });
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
        if config::XIP.iter().any(|xip| xip.contains(&data.as_ptr().addr())) || data.as_ptr().addr() % 4 != 0 {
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
        Ok(with_exposed_provenance(config::FLASH.start + offset))
    }

    fn unmap(&self, _offset: usize, _len: usize) {}
}

/// Makes the flash the boot flash. With code in place, the partition it runs
/// from is kept from being written.
pub(crate) fn init() {
    // The boot ROM's functions reject offsets beyond the size they were told,
    // which need not be the flash's.
    unsafe {
        let data = with_exposed_provenance::<*const u32>(rom::SPIFLASH_LEGACY_DATA).read_volatile();
        let id = data.read_volatile();
        rom::esp_rom_spiflash_config_param(id, config::FLASH.len() as u32, BLOCK_SIZE, SECTOR_SIZE as u32, PAGE_SIZE as u32, 0xffff);
    }
    let mut shared = SharedFlash::mapped(XipFlash { unlocked: AtomicBool::new(false) });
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

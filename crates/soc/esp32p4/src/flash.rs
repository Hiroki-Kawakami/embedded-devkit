/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The flash: mapped to the address space through the MMU and the L2 cache, and
 * erased and written with the boot ROM's functions by `soc_esp::flash`.
 */

use devkit_config::target;
use soc_esp::flash::{Config, Rom};

use crate::interrupt::runs_from_flash;
use crate::regs::HP_SYS_CLKRST;
use crate::rom;

/// Where the MMU maps the flash, for both code and data.
pub const XIP_BASE: usize = 0x4000_0000;
pub const MMU_PAGE_SIZE: usize = 0x1_0000;
const MMU_PAGES: usize = 1024;
const L2_CACHE_128K: u32 = 9;
const L2_CACHE_WAYS: u32 = 8;
const L2_CACHE_LINE_64B: u32 = 3;
const CLOCK_SPLL: u32 = 1;
/// Of the 480 MHz of the SPLL.
const CLOCK_DIV: u32 = 6;
/// The caches that hold what is read from the flash.
const FLASH_CACHES: u32 = rom::CACHE_MAP_ALL;

/// Makes the L2 cache 128 KB, from the 256 KB it has after a reset, which frees
/// the SRAM below its end at `0x4ffc0000` down to `0x4ffa0000`.
///
/// # Safety
/// Nothing may use the flash, or that SRAM, meanwhile.
pub(crate) unsafe fn shrink_l2_cache() {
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

/// Reads the flash at 80 MHz, from the 20 MHz that the boot ROM leaves it at.
///
/// # Safety
/// Nothing may run from or read the flash meanwhile.
pub(crate) unsafe fn speed_up() {
    HP_SYS_CLKRST.soc_clk_ctrl0().modify(|w| w.set_reg_flash_sys_clk_en(true));
    HP_SYS_CLKRST.peri_clk_ctrl00().modify(|w| {
        w.set_reg_flash_pll_clk_en(true);
        w.set_reg_flash_clk_src_sel(CLOCK_SPLL);
    });
    HP_SYS_CLKRST.peri_clk_ctrl00().modify(|w| w.set_reg_flash_core_clk_div_num(CLOCK_DIV - 1));
    HP_SYS_CLKRST.peri_clk_ctrl00().modify(|w| w.set_reg_flash_core_clk_en(true));
    unsafe { rom::esp_rom_spiflash_config_clk(1, 0) };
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

static FLASH: Config = Config {
    flash: target::FLASH,
    xip: target::XIP,
    rom: Rom {
        cache_suspend: rom::CACHE_SUSPEND_L2_CACHE,
        cache_resume: rom::CACHE_RESUME_L2_CACHE,
        cache_invalidate_addr: rom::CACHE_INVALIDATE_ADDR,
        cache_map: Some(FLASH_CACHES),
        spiflash_unlock: rom::ESP_ROM_SPIFLASH_UNLOCK,
        spiflash_erase_sector: rom::ESP_ROM_SPIFLASH_ERASE_SECTOR,
        spiflash_write: rom::ESP_ROM_SPIFLASH_WRITE,
        spiflash_config_param: rom::ESP_ROM_SPIFLASH_CONFIG_PARAM,
        spiflash_data: rom::SPIFLASH_LEGACY_DATA,
    },
};

/// Makes the flash the boot flash.
pub(crate) fn init() {
    soc_esp::flash::init(&FLASH, runs_from_flash());
}

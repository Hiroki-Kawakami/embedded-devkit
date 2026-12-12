/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The flash: mapped to the address space through the MMU and the cache, and
 * erased and written with the boot ROM's functions by `soc_esp::flash`.
 */

use devkit_config::target;
use soc_esp::flash::{Config, Rom};

use crate::interrupt::runs_from_flash;
use crate::regs::EXTMEM;
use crate::rom;

/// Where the MMU maps the flash, for both code and data.
pub const XIP_BASE: usize = 0x4200_0000;
pub const MMU_PAGE_SIZE: usize = 0x1_0000;
const MMU_PAGES: usize = 256;
const MMU_ACCESS_FLASH: u32 = 0;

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
        let autoload = rom::Cache_Disable_ICache();
        rom::Cache_MMU_Init();
        let result = rom::Cache_MSPI_MMU_Set(0, MMU_ACCESS_FLASH, XIP_BASE as u32, 0, 64, pages as u32, 0);
        EXTMEM.l1_cache_ctrl().modify(|w| {
            w.set_l1_cache_shut_ibus(false);
            w.set_l1_cache_shut_dbus(false);
        });
        rom::Cache_Invalidate_ICache_All();
        rom::Cache_Enable_ICache(autoload);
        result == 0
    }
}

/// Makes code that was written to SRAM visible to the core, before its
/// `fence.i`: nothing, as SRAM is not cached.
pub fn sync_code() {}

/// Where the boot ROM keeps a pointer to the parameters of its flash functions.
const ROM_FLASH_DATA: usize = 0x4087_ffec;

static FLASH: Config = Config {
    flash: target::FLASH,
    xip: target::XIP,
    rom: Rom {
        cache_suspend: rom::CACHE_DISABLE_ICACHE,
        cache_resume: rom::CACHE_ENABLE_ICACHE,
        cache_invalidate_addr: rom::CACHE_INVALIDATE_ADDR,
        cache_map: None,
        spiflash_unlock: rom::ESP_ROM_SPIFLASH_UNLOCK,
        spiflash_erase_sector: rom::ESP_ROM_SPIFLASH_ERASE_SECTOR,
        spiflash_write: rom::ESP_ROM_SPIFLASH_WRITE,
        spiflash_config_param: rom::ESP_ROM_SPIFLASH_CONFIG_PARAM,
        spiflash_data: ROM_FLASH_DATA,
    },
};

/// Makes the flash the boot flash.
pub(crate) fn init() {
    soc_esp::flash::init(&FLASH, runs_from_flash());
}

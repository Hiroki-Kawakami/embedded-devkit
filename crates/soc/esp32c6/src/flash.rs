/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Mapping the flash to the address space, through the MMU and the cache.
 */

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

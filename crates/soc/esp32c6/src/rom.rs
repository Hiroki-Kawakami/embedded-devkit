/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Functions of the boot ROM, at the addresses of esp32c6.rom.ld of ESP-IDF.
 */

macro_rules! rom {
    ($(fn $name:ident($($arg:ident: $ty:ty),*) $(-> $ret:ty)? = $address:expr;)*) => {
        $(
            /// # Safety
            /// As the ROM's function of the same name.
            #[inline(always)]
            #[allow(non_snake_case)]
            pub unsafe fn $name($($arg: $ty),*) $(-> $ret)? {
                let f: unsafe extern "C" fn($($ty),*) $(-> $ret)? =
                    unsafe { core::mem::transmute::<usize, _>($address as usize) };
                unsafe { f($($arg),*) }
            }
        )*
    };
}

/// Also for assembly.
pub const CACHE_DISABLE_ICACHE: u32 = 0x4000_0690;
pub const CACHE_ENABLE_ICACHE: u32 = 0x4000_0694;
pub const CACHE_INVALIDATE_ADDR: u32 = 0x4000_0648;
pub const ESP_ROM_SPIFLASH_ERASE_SECTOR: u32 = 0x4000_0144;
pub const ESP_ROM_SPIFLASH_WRITE: u32 = 0x4000_014c;
pub const ESP_ROM_SPIFLASH_UNLOCK: u32 = 0x4000_0154;

rom! {
    fn Cache_Disable_ICache() -> u32 = CACHE_DISABLE_ICACHE;
    fn Cache_Enable_ICache(autoload: u32) = CACHE_ENABLE_ICACHE;
    fn Cache_Invalidate_ICache_All() = 0x4000_064c;
    fn Cache_MMU_Init() = 0x4000_06b4;
    fn Cache_MSPI_MMU_Set(sensitive: u32, ext_ram: u32, vaddr: u32, paddr: u32, psize: u32, num: u32, fixed: u32) -> i32 = 0x4000_06b8;
    fn esp_rom_spiflash_attach(ishspi: u32, legacy: bool) = 0x4000_01dc;
    fn esp_rom_spiflash_config_param(id: u32, size: u32, block: u32, sector: u32, page: u32, status_mask: u32) -> u32 = 0x4000_0160;
    fn esprv_intc_int_set_priority(interrupt: i32, priority: i32) = 0x4000_0718;
    fn esprv_intc_int_set_threshold(threshold: i32) = 0x4000_071c;
    fn esprv_intc_int_enable(mask: u32) = 0x4000_0720;
    fn esprv_intc_int_set_type(interrupt: i32, kind: i32) = 0x4000_0728;
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Functions of the boot ROM, at the addresses of the esp32c6.rom*.ld files of
 * ESP-IDF.
 */

/// Also for `soc_esp::flash`.
pub const CACHE_DISABLE_ICACHE: u32 = 0x4000_0690;
pub const CACHE_ENABLE_ICACHE: u32 = 0x4000_0694;
pub const CACHE_INVALIDATE_ADDR: u32 = 0x4000_0648;
pub const ESP_ROM_SPIFLASH_ERASE_SECTOR: u32 = 0x4000_0144;
pub const ESP_ROM_SPIFLASH_WRITE: u32 = 0x4000_014c;
pub const ESP_ROM_SPIFLASH_UNLOCK: u32 = 0x4000_0154;
pub const ESP_ROM_SPIFLASH_CONFIG_PARAM: u32 = 0x4000_0160;

soc_esp::rom! {
    fn Cache_Disable_ICache() -> u32 = CACHE_DISABLE_ICACHE;
    fn Cache_Enable_ICache(autoload: u32) = CACHE_ENABLE_ICACHE;
    fn Cache_Invalidate_ICache_All() = 0x4000_064c;
    fn Cache_MMU_Init() = 0x4000_06b4;
    fn Cache_MSPI_MMU_Set(sensitive: u32, ext_ram: u32, vaddr: u32, paddr: u32, psize: u32, num: u32, fixed: u32) -> i32 = 0x4000_06b8;
    fn esp_rom_spiflash_attach(ishspi: u32, legacy: bool) = 0x4000_01dc;
    fn ets_update_cpu_frequency(mhz: u32) = 0x4000_0048;
    fn software_reset() = 0x4000_0090;
    fn phy_disable_low_rate() = 0x4000_11fc;
    fn esprv_intc_int_set_priority(interrupt: i32, priority: i32) = 0x4000_0718;
    fn esprv_intc_int_set_threshold(threshold: i32) = 0x4000_071c;
    fn esprv_intc_int_enable(mask: u32) = 0x4000_0720;
    fn esprv_intc_int_set_type(interrupt: i32, kind: i32) = 0x4000_0728;
}

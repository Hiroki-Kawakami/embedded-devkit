/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Functions of the boot ROM, at the addresses of esp32p4.rom.eco0_4.ld of
 * ESP-IDF, which is that of revisions before 3.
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
pub const CACHE_SUSPEND_L2_CACHE: u32 = 0x4fc0_0508;
pub const CACHE_RESUME_L2_CACHE: u32 = 0x4fc0_050c;
pub const CACHE_INVALIDATE_ADDR: u32 = 0x4fc0_03e4;
pub const ESP_ROM_SPIFLASH_ERASE_SECTOR: u32 = 0x4fc0_014c;
pub const ESP_ROM_SPIFLASH_WRITE: u32 = 0x4fc0_0154;
pub const ESP_ROM_SPIFLASH_UNLOCK: u32 = 0x4fc0_015c;

/// Where the boot ROM keeps a pointer to the parameters of its flash functions,
/// starting with the flash's ID.
pub const SPIFLASH_LEGACY_DATA: usize = 0x4ff3_ffe8;

/// `map` of the cache functions.
pub const CACHE_MAP_L1_ICACHE_0: u32 = 1 << 0;
pub const CACHE_MAP_L1_ICACHE_1: u32 = 1 << 1;
pub const CACHE_MAP_L1_DCACHE: u32 = 1 << 4;
pub const CACHE_MAP_L2_CACHE: u32 = 1 << 5;
pub const CACHE_MAP_ALL: u32 = CACHE_MAP_L1_ICACHE_0 | CACHE_MAP_L1_ICACHE_1 | CACHE_MAP_L1_DCACHE | CACHE_MAP_L2_CACHE;

/// `mode` of `esp_rom_spi_set_op_mode`: octal lines, both clock edges.
#[cfg(devkit_psram_type = "ap-hex")]
pub const SPI_MODE_OPI_DTR: i32 = 7;

/// A transaction of `esp_rom_spi_cmd_config`. Lengths are in bits.
#[cfg(devkit_psram_type = "ap-hex")]
#[repr(C)]
pub struct SpiCommand {
    pub cmd: u16,
    pub cmd_bits: u16,
    pub addr: *mut u32,
    pub addr_bits: u32,
    pub tx: *mut u32,
    pub tx_bits: u32,
    pub rx: *mut u32,
    pub rx_bits: u32,
    pub dummy_bits: u32,
}

rom! {
    fn Cache_Set_L2_Cache_Mode(size: u32, ways: u32, line_size: u32) = 0x4fc0_03d4;
    fn Cache_Invalidate_All(map: u32) = 0x4fc0_0404;
    fn Cache_Invalidate_Addr(map: u32, addr: u32, size: u32) -> i32 = CACHE_INVALIDATE_ADDR;
    fn Cache_WriteBack_Addr(map: u32, addr: u32, size: u32) -> i32 = 0x4fc0_03f4;
    fn Cache_WriteBack_All(map: u32) = 0x4fc0_0414;
    fn Cache_Disable_L2_Cache() -> u32 = 0x4fc0_0500;
    fn Cache_Enable_L2_Cache(autoload: u32) = 0x4fc0_0504;
    fn Cache_FLASH_MMU_Init() = 0x4fc0_0510;
    fn Cache_FLASH_MMU_Set(sensitive: u32, vaddr: u32, paddr: u32, psize: u32, num: u32, fixed: u32) -> i32 = 0x4fc0_0518;
    fn ets_set_appcpu_boot_addr(address: u32) = 0x4fc0_00a8;
    fn ets_update_cpu_frequency(ticks_per_us: u32) = 0x4fc0_0044;
    fn esp_rom_spiflash_attach(ishspi: u32, legacy: bool) = 0x4fc0_01e8;
    fn esp_rom_spiflash_config_param(id: u32, size: u32, block: u32, sector: u32, page: u32, status_mask: u32) -> u32 = 0x4fc0_0168;
}

#[cfg(devkit_psram_type = "ap-hex")]
rom! {
    fn Cache_PSRAM_MMU_Init() = 0x4fc0_0514;
    fn Cache_PSRAM_MMU_Set(sensitive: u32, vaddr: u32, paddr: u32, psize: u32, num: u32, fixed: u32) -> i32 = 0x4fc0_0520;
    fn esp_rom_spi_cmd_config(spi: i32, command: *mut SpiCommand) = 0x4fc0_0108;
    fn esp_rom_spi_cmd_start(spi: i32, rx: *mut u8, rx_len: u16, cs_mask: u8, write_erase: bool) = 0x4fc0_010c;
    fn esp_rom_spi_set_op_mode(spi: i32, mode: i32) = 0x4fc0_0110;
}

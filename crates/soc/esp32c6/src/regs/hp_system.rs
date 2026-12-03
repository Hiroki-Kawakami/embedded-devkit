/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/hp_system_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct HpSystem {
    address: usize,
}

impl HpSystem {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn external_device_encrypt_decrypt_control(self) -> Reg<ExternalDeviceEncryptDecryptControl, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn sram_usage_conf(self) -> Reg<SramUsageConf, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn sec_dpa_conf(self) -> Reg<SecDpaConf, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn cpu_peri_timeout_conf(self) -> Reg<CpuPeriTimeoutConf, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn cpu_peri_timeout_addr(self) -> Reg<CpuPeriTimeoutAddr, R> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn cpu_peri_timeout_uid(self) -> Reg<CpuPeriTimeoutUid, R> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn hp_peri_timeout_conf(self) -> Reg<HpPeriTimeoutConf, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn hp_peri_timeout_addr(self) -> Reg<HpPeriTimeoutAddr, R> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn hp_peri_timeout_uid(self) -> Reg<HpPeriTimeoutUid, R> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn modem_peri_timeout_conf(self) -> Reg<ModemPeriTimeoutConf, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn modem_peri_timeout_addr(self) -> Reg<ModemPeriTimeoutAddr, R> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn modem_peri_timeout_uid(self) -> Reg<ModemPeriTimeoutUid, R> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn sdio_ctrl(self) -> Reg<SdioCtrl, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn retention_conf(self) -> Reg<RetentionConf, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn rom_table_lock(self) -> Reg<RomTableLock, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn rom_table(self) -> Reg<RomTable, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn core_debug_runstall_conf(self) -> Reg<CoreDebugRunstallConf, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn mem_test_conf(self) -> Reg<MemTestConf, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn rnd_eco(self) -> Reg<RndEco, RW> { unsafe { Reg::new(self.address + 0x3e0) } }
    pub const fn rnd_eco_low(self) -> Reg<RndEcoLow, W> { unsafe { Reg::new(self.address + 0x3e4) } }
    pub const fn rnd_eco_high(self) -> Reg<RndEcoHigh, W> { unsafe { Reg::new(self.address + 0x3e8) } }
    pub const fn clock_gate(self) -> Reg<ClockGate, RW> { unsafe { Reg::new(self.address + 0x3f8) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ExternalDeviceEncryptDecryptControl(pub u32);

impl ExternalDeviceEncryptDecryptControl {
    pub const fn enable_spi_manual_encrypt(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_enable_spi_manual_encrypt(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn enable_download_db_encrypt(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_enable_download_db_encrypt(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn enable_download_g0cb_decrypt(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_enable_download_g0cb_decrypt(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn enable_download_manual_encrypt(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_enable_download_manual_encrypt(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SramUsageConf(pub u32);

impl SramUsageConf {
    pub const fn cache_usage(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn sram_usage(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_sram_usage(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn mac_dump_alloc(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_mac_dump_alloc(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SecDpaConf(pub u32);

impl SecDpaConf {
    pub const fn sec_dpa_level(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_sec_dpa_level(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn sec_dpa_cfg_sel(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_sec_dpa_cfg_sel(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CpuPeriTimeoutConf(pub u32);

impl CpuPeriTimeoutConf {
    pub const fn cpu_peri_timeout_thres(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_cpu_peri_timeout_thres(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn set_cpu_peri_timeout_int_clear(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn cpu_peri_timeout_protect_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_cpu_peri_timeout_protect_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CpuPeriTimeoutAddr(pub u32);

impl CpuPeriTimeoutAddr {
    pub const fn cpu_peri_timeout_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CpuPeriTimeoutUid(pub u32);

impl CpuPeriTimeoutUid {
    pub const fn cpu_peri_timeout_uid(self) -> u32 { get(self.0, 0, 7) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpPeriTimeoutConf(pub u32);

impl HpPeriTimeoutConf {
    pub const fn hp_peri_timeout_thres(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_hp_peri_timeout_thres(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn set_hp_peri_timeout_int_clear(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn hp_peri_timeout_protect_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_hp_peri_timeout_protect_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpPeriTimeoutAddr(pub u32);

impl HpPeriTimeoutAddr {
    pub const fn hp_peri_timeout_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpPeriTimeoutUid(pub u32);

impl HpPeriTimeoutUid {
    pub const fn hp_peri_timeout_uid(self) -> u32 { get(self.0, 0, 7) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ModemPeriTimeoutConf(pub u32);

impl ModemPeriTimeoutConf {
    pub const fn modem_peri_timeout_thres(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_modem_peri_timeout_thres(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn set_modem_peri_timeout_int_clear(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn modem_peri_timeout_protect_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_modem_peri_timeout_protect_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ModemPeriTimeoutAddr(pub u32);

impl ModemPeriTimeoutAddr {
    pub const fn modem_peri_timeout_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ModemPeriTimeoutUid(pub u32);

impl ModemPeriTimeoutUid {
    pub const fn modem_peri_timeout_uid(self) -> u32 { get(self.0, 0, 7) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SdioCtrl(pub u32);

impl SdioCtrl {
    pub const fn dis_sdio_prob(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dis_sdio_prob(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn sdio_win_access_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sdio_win_access_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RetentionConf(pub u32);

impl RetentionConf {
    pub const fn retention_disable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_retention_disable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RomTableLock(pub u32);

impl RomTableLock {
    pub const fn rom_table_lock(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rom_table_lock(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RomTable(pub u32);

impl RomTable {
    pub const fn rom_table(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rom_table(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreDebugRunstallConf(pub u32);

impl CoreDebugRunstallConf {
    pub const fn core_debug_runstall_enable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_core_debug_runstall_enable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MemTestConf(pub u32);

impl MemTestConf {
    pub const fn hp_mem_wpulse(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_hp_mem_wpulse(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn hp_mem_wa(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_hp_mem_wa(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
    pub const fn hp_mem_ra(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_hp_mem_ra(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RndEco(pub u32);

impl RndEco {
    pub const fn set_redcy_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn redcy_result(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RndEcoLow(pub u32);

impl RndEcoLow {
    pub const fn set_redcy_low(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RndEcoHigh(pub u32);

impl RndEcoHigh {
    pub const fn set_redcy_high(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClockGate(pub u32);

impl ClockGate {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/hp_system_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct HpSystem {
    address: usize,
}

impl HpSystem {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn ver_date(self) -> Reg<VerDate, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn clk_en(self) -> Reg<ClkEn, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn cpu_int_from_cpu(self, n: usize) -> Reg<CpuIntFromCpu, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x10 + n * 0x4) } }
    pub const fn cache_clk_config(self) -> Reg<CacheClkConfig, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn cache_reset_config(self) -> Reg<CacheResetConfig, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn dma_addr_ctrl(self) -> Reg<DmaAddrCtrl, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn tcm_ram_wrr_config(self) -> Reg<TcmRamWrrConfig, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn tcm_sw_parity_bwe_mask(self) -> Reg<TcmSwParityBweMask, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn tcm_ram_pwr_ctrl0(self) -> Reg<TcmRamPwrCtrl0, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn l2_rom_pwr_ctrl0(self) -> Reg<L2RomPwrCtrl0, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn probea_ctrl(self) -> Reg<ProbeaCtrl, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn probeb_ctrl(self) -> Reg<ProbebCtrl, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn probe_out(self) -> Reg<ProbeOut, R> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn l2_mem_ram_pwr_ctrl0(self) -> Reg<L2MemRamPwrCtrl0, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn cpu_corestalled_st(self) -> Reg<CpuCorestalledSt, R> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn crypto_ctrl(self) -> Reg<CryptoCtrl, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn gpio_o_hold_ctrl0(self) -> Reg<GpioOHoldCtrl0, RW> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn gpio_o_hold_ctrl1(self) -> Reg<GpioOHoldCtrl1, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn rdn_eco_cs(self) -> Reg<RdnEcoCs, RW> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn cache_apb_postw_en(self) -> Reg<CacheApbPostwEn, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn l2_mem_subsize(self) -> Reg<L2MemSubsize, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn l2_mem_int_raw(self) -> Reg<L2MemIntRaw, RW> { unsafe { Reg::new(self.address + 0x9c) } }
    pub const fn l2_mem_int_st(self) -> Reg<L2MemIntSt, R> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn l2_mem_int_ena(self) -> Reg<L2MemIntEna, RW> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn l2_mem_int_clr(self) -> Reg<L2MemIntClr, W> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn l2_mem_l2_ram_ecc(self) -> Reg<L2MemL2RamEcc, RW> { unsafe { Reg::new(self.address + 0xac) } }
    pub const fn l2_mem_int_record0(self) -> Reg<L2MemIntRecord0, R> { unsafe { Reg::new(self.address + 0xb0) } }
    pub const fn l2_mem_int_record1(self) -> Reg<L2MemIntRecord1, R> { unsafe { Reg::new(self.address + 0xb4) } }
    pub const fn l2_mem_l2_cache_ecc(self) -> Reg<L2MemL2CacheEcc, RW> { unsafe { Reg::new(self.address + 0xc4) } }
    pub const fn l1cache_bus_id(self, n: usize) -> Reg<L1cacheBusId, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xc8 + n * 0x4) } }
    pub const fn l2_mem_rdn_eco_cs(self) -> Reg<L2MemRdnEcoCs, RW> { unsafe { Reg::new(self.address + 0xd8) } }
    pub const fn l2_mem_rdn_eco_low(self) -> Reg<L2MemRdnEcoLow, RW> { unsafe { Reg::new(self.address + 0xdc) } }
    pub const fn l2_mem_rdn_eco_high(self) -> Reg<L2MemRdnEcoHigh, RW> { unsafe { Reg::new(self.address + 0xe0) } }
    pub const fn tcm_rdn_eco_cs(self) -> Reg<TcmRdnEcoCs, RW> { unsafe { Reg::new(self.address + 0xe4) } }
    pub const fn tcm_rdn_eco_low(self) -> Reg<TcmRdnEcoLow, RW> { unsafe { Reg::new(self.address + 0xe8) } }
    pub const fn tcm_rdn_eco_high(self) -> Reg<TcmRdnEcoHigh, RW> { unsafe { Reg::new(self.address + 0xec) } }
    pub const fn gpio_ded_hold_ctrl(self) -> Reg<GpioDedHoldCtrl, RW> { unsafe { Reg::new(self.address + 0xf0) } }
    pub const fn l2_mem_sw_ecc_bwe_mask(self) -> Reg<L2MemSwEccBweMask, RW> { unsafe { Reg::new(self.address + 0xf4) } }
    pub const fn usb20otg_mem_ctrl(self) -> Reg<Usb20otgMemCtrl, RW> { unsafe { Reg::new(self.address + 0xf8) } }
    pub const fn tcm_int_raw(self) -> Reg<TcmIntRaw, RW> { unsafe { Reg::new(self.address + 0xfc) } }
    pub const fn tcm_int_st(self) -> Reg<TcmIntSt, R> { unsafe { Reg::new(self.address + 0x100) } }
    pub const fn tcm_int_ena(self) -> Reg<TcmIntEna, RW> { unsafe { Reg::new(self.address + 0x104) } }
    pub const fn tcm_int_clr(self) -> Reg<TcmIntClr, W> { unsafe { Reg::new(self.address + 0x108) } }
    pub const fn tcm_parity_int_record(self) -> Reg<TcmParityIntRecord, R> { unsafe { Reg::new(self.address + 0x10c) } }
    pub const fn l1_cache_pwr_ctrl(self) -> Reg<L1CachePwrCtrl, RW> { unsafe { Reg::new(self.address + 0x110) } }
    pub const fn l2_cache_pwr_ctrl(self) -> Reg<L2CachePwrCtrl, RW> { unsafe { Reg::new(self.address + 0x114) } }
    pub const fn cpu_waiti_conf(self) -> Reg<CpuWaitiConf, RW> { unsafe { Reg::new(self.address + 0x118) } }
    pub const fn core_debug_runstall_conf(self) -> Reg<CoreDebugRunstallConf, RW> { unsafe { Reg::new(self.address + 0x11c) } }
    pub const fn core_ahb_timeout(self) -> Reg<CoreAhbTimeout, RW> { unsafe { Reg::new(self.address + 0x120) } }
    pub const fn core_ibus_timeout(self) -> Reg<CoreIbusTimeout, RW> { unsafe { Reg::new(self.address + 0x124) } }
    pub const fn core_dbus_timeout(self) -> Reg<CoreDbusTimeout, RW> { unsafe { Reg::new(self.address + 0x128) } }
    pub const fn icm_cpu_h2x_cfg(self) -> Reg<IcmCpuH2xCfg, RW> { unsafe { Reg::new(self.address + 0x138) } }
    pub const fn peri1_apb_postw_en(self) -> Reg<Peri1ApbPostwEn, RW> { unsafe { Reg::new(self.address + 0x13c) } }
    pub const fn bitscrambler_peri_sel(self) -> Reg<BitscramblerPeriSel, RW> { unsafe { Reg::new(self.address + 0x140) } }
    pub const fn apb_sync_postw_en(self) -> Reg<ApbSyncPostwEn, RW> { unsafe { Reg::new(self.address + 0x144) } }
    pub const fn gdma_ctrl(self) -> Reg<GdmaCtrl, RW> { unsafe { Reg::new(self.address + 0x148) } }
    pub const fn gmac_ctrl0(self) -> Reg<GmacCtrl0, RW> { unsafe { Reg::new(self.address + 0x14c) } }
    pub const fn gmac_ctrl1(self) -> Reg<GmacCtrl1, R> { unsafe { Reg::new(self.address + 0x150) } }
    pub const fn gmac_ctrl2(self) -> Reg<GmacCtrl2, R> { unsafe { Reg::new(self.address + 0x154) } }
    pub const fn vpu_ctrl(self) -> Reg<VpuCtrl, RW> { unsafe { Reg::new(self.address + 0x158) } }
    pub const fn usbotg20_ctrl(self) -> Reg<Usbotg20Ctrl, RW> { unsafe { Reg::new(self.address + 0x15c) } }
    pub const fn tcm_err_resp_ctrl(self) -> Reg<TcmErrRespCtrl, RW> { unsafe { Reg::new(self.address + 0x160) } }
    pub const fn l2_mem_refresh(self) -> Reg<L2MemRefresh, RW> { unsafe { Reg::new(self.address + 0x164) } }
    pub const fn tcm_init(self) -> Reg<TcmInit, RW> { unsafe { Reg::new(self.address + 0x168) } }
    pub const fn tcm_parity_check_ctrl(self) -> Reg<TcmParityCheckCtrl, RW> { unsafe { Reg::new(self.address + 0x16c) } }
    pub const fn design_for_verification(self, n: usize) -> Reg<DesignForVerification, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x170 + n * 0x4) } }
    pub const fn psram_flash_addr_interchange(self) -> Reg<PsramFlashAddrInterchange, RW> { unsafe { Reg::new(self.address + 0x180) } }
    pub const fn ahb2axi_bresp_err_int_raw(self) -> Reg<Ahb2axiBrespErrIntRaw, RW> { unsafe { Reg::new(self.address + 0x188) } }
    pub const fn ahb2axi_bresp_err_int_st(self) -> Reg<Ahb2axiBrespErrIntSt, R> { unsafe { Reg::new(self.address + 0x18c) } }
    pub const fn ahb2axi_bresp_err_int_ena(self) -> Reg<Ahb2axiBrespErrIntEna, RW> { unsafe { Reg::new(self.address + 0x190) } }
    pub const fn ahb2axi_bresp_err_int_clr(self) -> Reg<Ahb2axiBrespErrIntClr, W> { unsafe { Reg::new(self.address + 0x194) } }
    pub const fn l2_mem_err_resp_ctrl(self) -> Reg<L2MemErrRespCtrl, RW> { unsafe { Reg::new(self.address + 0x198) } }
    pub const fn l2_mem_ahb_buffer_ctrl(self) -> Reg<L2MemAhbBufferCtrl, RW> { unsafe { Reg::new(self.address + 0x19c) } }
    pub const fn core_dmactive_lpcore(self) -> Reg<CoreDmactiveLpcore, R> { unsafe { Reg::new(self.address + 0x1a0) } }
    pub const fn core_err_resp_dis(self) -> Reg<CoreErrRespDis, RW> { unsafe { Reg::new(self.address + 0x1a4) } }
    pub const fn core_timeout_int_raw(self) -> Reg<CoreTimeoutIntRaw, RW> { unsafe { Reg::new(self.address + 0x1a8) } }
    pub const fn core_timeout_int_st(self) -> Reg<CoreTimeoutIntSt, R> { unsafe { Reg::new(self.address + 0x1ac) } }
    pub const fn core_timeout_int_ena(self) -> Reg<CoreTimeoutIntEna, RW> { unsafe { Reg::new(self.address + 0x1b0) } }
    pub const fn core_timeout_int_clr(self) -> Reg<CoreTimeoutIntClr, W> { unsafe { Reg::new(self.address + 0x1b4) } }
    pub const fn gpio_o_hys_ctrl0(self) -> Reg<GpioOHysCtrl0, RW> { unsafe { Reg::new(self.address + 0x1c0) } }
    pub const fn gpio_o_hys_ctrl1(self) -> Reg<GpioOHysCtrl1, RW> { unsafe { Reg::new(self.address + 0x1c4) } }
    pub const fn rsa_pd_ctrl(self) -> Reg<RsaPdCtrl, RW> { unsafe { Reg::new(self.address + 0x1d0) } }
    pub const fn ecc_pd_ctrl(self) -> Reg<EccPdCtrl, RW> { unsafe { Reg::new(self.address + 0x1d4) } }
    pub const fn rng_cfg(self) -> Reg<RngCfg, RW> { unsafe { Reg::new(self.address + 0x1d8) } }
    pub const fn uart_pd_ctrl(self) -> Reg<UartPdCtrl, RW> { unsafe { Reg::new(self.address + 0x1dc) } }
    pub const fn peri_mem_clk_force_on(self) -> Reg<PeriMemClkForceOn, RW> { unsafe { Reg::new(self.address + 0x1e0) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VerDate(pub u32);

impl VerDate {
    pub const fn reg_ver_date(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_reg_ver_date(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkEn(pub u32);

impl ClkEn {
    pub const fn reg_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CpuIntFromCpu(pub u32);

impl CpuIntFromCpu {
    pub const fn cpu_int_from_cpu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cpu_int_from_cpu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CacheClkConfig(pub u32);

impl CacheClkConfig {
    pub const fn reg_l2_cache_clk_on(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_l2_cache_clk_on(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_l1_d_cache_clk_on(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_l1_d_cache_clk_on(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_l1_i1_cache_clk_on(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_l1_i1_cache_clk_on(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_l1_i0_cache_clk_on(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_reg_l1_i0_cache_clk_on(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CacheResetConfig(pub u32);

impl CacheResetConfig {
    pub const fn reg_l1_d_cache_reset(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_l1_d_cache_reset(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_l1_i1_cache_reset(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_l1_i1_cache_reset(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_l1_i0_cache_reset(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_reg_l1_i0_cache_reset(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaAddrCtrl(pub u32);

impl DmaAddrCtrl {
    pub const fn reg_sys_dma_addr_sel(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_sys_dma_addr_sel(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TcmRamWrrConfig(pub u32);

impl TcmRamWrrConfig {
    pub const fn reg_tcm_ram_ibus0_wt(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_reg_tcm_ram_ibus0_wt(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn reg_tcm_ram_ibus1_wt(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_reg_tcm_ram_ibus1_wt(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
    pub const fn reg_tcm_ram_ibus2_wt(self) -> u32 { get(self.0, 6, 3) }
    pub const fn set_reg_tcm_ram_ibus2_wt(&mut self, value: u32) { set(&mut self.0, 6, 3, value) }
    pub const fn reg_tcm_ram_ibus3_wt(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_reg_tcm_ram_ibus3_wt(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn reg_tcm_ram_dbus0_wt(self) -> u32 { get(self.0, 12, 3) }
    pub const fn set_reg_tcm_ram_dbus0_wt(&mut self, value: u32) { set(&mut self.0, 12, 3, value) }
    pub const fn reg_tcm_ram_dbus1_wt(self) -> u32 { get(self.0, 15, 3) }
    pub const fn set_reg_tcm_ram_dbus1_wt(&mut self, value: u32) { set(&mut self.0, 15, 3, value) }
    pub const fn reg_tcm_ram_dbus2_wt(self) -> u32 { get(self.0, 18, 3) }
    pub const fn set_reg_tcm_ram_dbus2_wt(&mut self, value: u32) { set(&mut self.0, 18, 3, value) }
    pub const fn reg_tcm_ram_dbus3_wt(self) -> u32 { get(self.0, 21, 3) }
    pub const fn set_reg_tcm_ram_dbus3_wt(&mut self, value: u32) { set(&mut self.0, 21, 3, value) }
    pub const fn reg_tcm_ram_dma_wt(self) -> u32 { get(self.0, 24, 3) }
    pub const fn set_reg_tcm_ram_dma_wt(&mut self, value: u32) { set(&mut self.0, 24, 3, value) }
    pub const fn reg_tcm_ram_wrr_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_reg_tcm_ram_wrr_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TcmSwParityBweMask(pub u32);

impl TcmSwParityBweMask {
    pub const fn reg_tcm_sw_parity_bwe_mask_ctrl(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_tcm_sw_parity_bwe_mask_ctrl(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TcmRamPwrCtrl0(pub u32);

impl TcmRamPwrCtrl0 {
    pub const fn reg_hp_system_tcm_clk_force_on(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_hp_system_tcm_clk_force_on(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2RomPwrCtrl0(pub u32);

impl L2RomPwrCtrl0 {
    pub const fn reg_l2_rom_clk_force_on(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_l2_rom_clk_force_on(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProbeaCtrl(pub u32);

impl ProbeaCtrl {
    pub const fn reg_probe_a_mod_sel(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_reg_probe_a_mod_sel(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn reg_probe_a_top_sel(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_probe_a_top_sel(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn reg_probe_l_sel(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_reg_probe_l_sel(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
    pub const fn reg_probe_h_sel(self) -> u32 { get(self.0, 26, 2) }
    pub const fn set_reg_probe_h_sel(&mut self, value: u32) { set(&mut self.0, 26, 2, value) }
    pub const fn reg_probe_global_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_reg_probe_global_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProbebCtrl(pub u32);

impl ProbebCtrl {
    pub const fn reg_probe_b_mod_sel(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_reg_probe_b_mod_sel(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn reg_probe_b_top_sel(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_probe_b_top_sel(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn reg_probe_b_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_reg_probe_b_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProbeOut(pub u32);

impl ProbeOut {
    pub const fn reg_probe_top_out(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2MemRamPwrCtrl0(pub u32);

impl L2MemRamPwrCtrl0 {
    pub const fn reg_l2_mem_clk_force_on(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_l2_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CpuCorestalledSt(pub u32);

impl CpuCorestalledSt {
    pub const fn reg_core0_corestalled_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn reg_core1_corestalled_st(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CryptoCtrl(pub u32);

impl CryptoCtrl {
    pub const fn reg_enable_spi_manual_encrypt(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_enable_spi_manual_encrypt(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_enable_download_db_encrypt(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_enable_download_db_encrypt(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_enable_download_g0cb_decrypt(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_enable_download_g0cb_decrypt(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_enable_download_manual_encrypt(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_enable_download_manual_encrypt(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioOHoldCtrl0(pub u32);

impl GpioOHoldCtrl0 {
    pub const fn reg_gpio_0_hold_low(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_reg_gpio_0_hold_low(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioOHoldCtrl1(pub u32);

impl GpioOHoldCtrl1 {
    pub const fn reg_gpio_0_hold_high(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_reg_gpio_0_hold_high(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdnEcoCs(pub u32);

impl RdnEcoCs {
    pub const fn reg_hp_system_rdn_eco_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_hp_system_rdn_eco_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_hp_system_rdn_eco_result(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CacheApbPostwEn(pub u32);

impl CacheApbPostwEn {
    pub const fn reg_cache_apb_postw_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_cache_apb_postw_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2MemSubsize(pub u32);

impl L2MemSubsize {
    pub const fn reg_l2_mem_sub_blksize(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_reg_l2_mem_sub_blksize(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2MemIntRaw(pub u32);

impl L2MemIntRaw {
    pub const fn reg_l2_mem_ecc_err_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_l2_mem_ecc_err_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_l2_mem_exceed_addr_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_l2_mem_exceed_addr_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_l2_mem_err_resp_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_l2_mem_err_resp_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2MemIntSt(pub u32);

impl L2MemIntSt {
    pub const fn reg_l2_mem_ecc_err_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn reg_l2_mem_exceed_addr_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn reg_l2_mem_err_resp_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2MemIntEna(pub u32);

impl L2MemIntEna {
    pub const fn reg_l2_mem_ecc_err_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_l2_mem_ecc_err_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_l2_mem_exceed_addr_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_l2_mem_exceed_addr_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_l2_mem_err_resp_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_l2_mem_err_resp_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2MemIntClr(pub u32);

impl L2MemIntClr {
    pub const fn set_reg_l2_mem_ecc_err_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_reg_l2_mem_exceed_addr_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_reg_l2_mem_err_resp_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2MemL2RamEcc(pub u32);

impl L2MemL2RamEcc {
    pub const fn reg_l2_ram_unit0_ecc_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_l2_ram_unit0_ecc_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_l2_ram_unit1_ecc_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_l2_ram_unit1_ecc_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_l2_ram_unit2_ecc_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_l2_ram_unit2_ecc_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_l2_ram_unit3_ecc_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_l2_ram_unit3_ecc_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_l2_ram_unit4_ecc_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_l2_ram_unit4_ecc_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_l2_ram_unit5_ecc_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_reg_l2_ram_unit5_ecc_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2MemIntRecord0(pub u32);

impl L2MemIntRecord0 {
    pub const fn reg_l2_mem_exceed_addr_int_addr(self) -> u32 { get(self.0, 0, 21) }
    pub const fn reg_l2_mem_exceed_addr_int_we(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn reg_l2_mem_exceed_addr_int_master(self) -> u32 { get(self.0, 22, 3) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2MemIntRecord1(pub u32);

impl L2MemIntRecord1 {
    pub const fn reg_l2_mem_ecc_err_int_addr(self) -> u32 { get(self.0, 0, 15) }
    pub const fn reg_l2_mem_ecc_one_bit_err(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn reg_l2_mem_ecc_two_bit_err(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn reg_l2_mem_ecc_err_bit(self) -> u32 { get(self.0, 17, 9) }
    pub const fn reg_l2_cache_err_bank(self) -> bool { get(self.0, 26, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2MemL2CacheEcc(pub u32);

impl L2MemL2CacheEcc {
    pub const fn reg_l2_cache_ecc_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_l2_cache_ecc_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1cacheBusId(pub u32);

impl L1cacheBusId {
    pub const fn reg_l1_cache_bus_id(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_l1_cache_bus_id(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2MemRdnEcoCs(pub u32);

impl L2MemRdnEcoCs {
    pub const fn reg_l2_mem_rdn_eco_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_l2_mem_rdn_eco_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_l2_mem_rdn_eco_result(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2MemRdnEcoLow(pub u32);

impl L2MemRdnEcoLow {
    pub const fn reg_l2_mem_rdn_eco_low(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_reg_l2_mem_rdn_eco_low(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2MemRdnEcoHigh(pub u32);

impl L2MemRdnEcoHigh {
    pub const fn reg_l2_mem_rdn_eco_high(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_reg_l2_mem_rdn_eco_high(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TcmRdnEcoCs(pub u32);

impl TcmRdnEcoCs {
    pub const fn reg_hp_system_tcm_rdn_eco_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_hp_system_tcm_rdn_eco_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_hp_system_tcm_rdn_eco_result(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TcmRdnEcoLow(pub u32);

impl TcmRdnEcoLow {
    pub const fn reg_hp_system_tcm_rdn_eco_low(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_reg_hp_system_tcm_rdn_eco_low(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TcmRdnEcoHigh(pub u32);

impl TcmRdnEcoHigh {
    pub const fn reg_hp_system_tcm_rdn_eco_high(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_reg_hp_system_tcm_rdn_eco_high(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioDedHoldCtrl(pub u32);

impl GpioDedHoldCtrl {
    pub const fn reg_gpio_ded_hold(self) -> u32 { get(self.0, 0, 26) }
    pub const fn set_reg_gpio_ded_hold(&mut self, value: u32) { set(&mut self.0, 0, 26, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2MemSwEccBweMask(pub u32);

impl L2MemSwEccBweMask {
    pub const fn reg_l2_mem_sw_ecc_bwe_mask_ctrl(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_l2_mem_sw_ecc_bwe_mask_ctrl(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Usb20otgMemCtrl(pub u32);

impl Usb20otgMemCtrl {
    pub const fn reg_usb20_mem_clk_force_on(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_usb20_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TcmIntRaw(pub u32);

impl TcmIntRaw {
    pub const fn tcm_parity_err_int_raw(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_tcm_parity_err_int_raw(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TcmIntSt(pub u32);

impl TcmIntSt {
    pub const fn tcm_parity_err_int_st(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TcmIntEna(pub u32);

impl TcmIntEna {
    pub const fn tcm_parity_err_int_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_tcm_parity_err_int_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TcmIntClr(pub u32);

impl TcmIntClr {
    pub const fn set_tcm_parity_err_int_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TcmParityIntRecord(pub u32);

impl TcmParityIntRecord {
    pub const fn tcm_parity_err_int_addr(self) -> u32 { get(self.0, 0, 13) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CachePwrCtrl(pub u32);

impl L1CachePwrCtrl {
    pub const fn reg_l1_cache_mem_fo(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_reg_l1_cache_mem_fo(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CachePwrCtrl(pub u32);

impl L2CachePwrCtrl {
    pub const fn reg_l2_cache_mem_fo(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_reg_l2_cache_mem_fo(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CpuWaitiConf(pub u32);

impl CpuWaitiConf {
    pub const fn cpu_wait_mode_force_on(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cpu_wait_mode_force_on(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn cpu_waiti_delay_num(self) -> u32 { get(self.0, 1, 4) }
    pub const fn set_cpu_waiti_delay_num(&mut self, value: u32) { set(&mut self.0, 1, 4, value) }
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
pub struct CoreAhbTimeout(pub u32);

impl CoreAhbTimeout {
    pub const fn core_ahb_timeout_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_core_ahb_timeout_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn core_ahb_timeout_thres(self) -> u32 { get(self.0, 1, 16) }
    pub const fn set_core_ahb_timeout_thres(&mut self, value: u32) { set(&mut self.0, 1, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreIbusTimeout(pub u32);

impl CoreIbusTimeout {
    pub const fn core_ibus_timeout_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_core_ibus_timeout_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn core_ibus_timeout_thres(self) -> u32 { get(self.0, 1, 16) }
    pub const fn set_core_ibus_timeout_thres(&mut self, value: u32) { set(&mut self.0, 1, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreDbusTimeout(pub u32);

impl CoreDbusTimeout {
    pub const fn core_dbus_timeout_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_core_dbus_timeout_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn core_dbus_timeout_thres(self) -> u32 { get(self.0, 1, 16) }
    pub const fn set_core_dbus_timeout_thres(&mut self, value: u32) { set(&mut self.0, 1, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IcmCpuH2xCfg(pub u32);

impl IcmCpuH2xCfg {
    pub const fn cpu_icm_h2x_post_wr_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cpu_icm_h2x_post_wr_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn cpu_icm_h2x_cut_through_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_cpu_icm_h2x_cut_through_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn cpu_icm_h2x_bridge_busy(self) -> bool { get(self.0, 2, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Peri1ApbPostwEn(pub u32);

impl Peri1ApbPostwEn {
    pub const fn peri1_apb_postw_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_peri1_apb_postw_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BitscramblerPeriSel(pub u32);

impl BitscramblerPeriSel {
    pub const fn bitscrambler_peri_rx_sel(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_bitscrambler_peri_rx_sel(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn bitscrambler_peri_tx_sel(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_bitscrambler_peri_tx_sel(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ApbSyncPostwEn(pub u32);

impl ApbSyncPostwEn {
    pub const fn gmac_apb_postw_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gmac_apb_postw_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn dsi_host_apb_postw_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_dsi_host_apb_postw_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn csi_host_apb_sync_postw_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_csi_host_apb_sync_postw_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn csi_host_apb_async_postw_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_csi_host_apb_async_postw_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GdmaCtrl(pub u32);

impl GdmaCtrl {
    pub const fn debug_ch_num(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_debug_ch_num(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GmacCtrl0(pub u32);

impl GmacCtrl0 {
    pub const fn ptp_pps(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn sbd_flowctrl(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sbd_flowctrl(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn phy_intf_sel(self) -> u32 { get(self.0, 2, 3) }
    pub const fn set_phy_intf_sel(&mut self, value: u32) { set(&mut self.0, 2, 3, value) }
    pub const fn gmac_mem_clk_force_on(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gmac_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gmac_rst_clk_tx_n(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gmac_rst_clk_rx_n(self) -> bool { get(self.0, 7, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GmacCtrl1(pub u32);

impl GmacCtrl1 {
    pub const fn ptp_timestamp_l(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GmacCtrl2(pub u32);

impl GmacCtrl2 {
    pub const fn ptp_timestamp_h(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VpuCtrl(pub u32);

impl VpuCtrl {
    pub const fn ppa_lslp_mem_pd(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ppa_lslp_mem_pd(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn jpeg_sdslp_mem_pd(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_jpeg_sdslp_mem_pd(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn jpeg_lslp_mem_pd(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_jpeg_lslp_mem_pd(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn jpeg_dslp_mem_pd(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_jpeg_dslp_mem_pd(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn dma2d_lslp_mem_pd(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_dma2d_lslp_mem_pd(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Usbotg20Ctrl(pub u32);

impl Usbotg20Ctrl {
    pub const fn otg_phy_test_done(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn usb_mem_aux_ctrl(self) -> u32 { get(self.0, 1, 14) }
    pub const fn set_usb_mem_aux_ctrl(&mut self, value: u32) { set(&mut self.0, 1, 14, value) }
    pub const fn phy_suspendm(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_phy_suspendm(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn phy_suspend_force_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_phy_suspend_force_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn phy_rstn(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_phy_rstn(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn phy_reset_force_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_phy_reset_force_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn phy_pll_force_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_phy_pll_force_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn phy_pll_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_phy_pll_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn otg_suspendm(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_otg_suspendm(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn otg_phy_txbitstuff_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_otg_phy_txbitstuff_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn otg_phy_refclk_mode(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_otg_phy_refclk_mode(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn otg_phy_bisten(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_otg_phy_bisten(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TcmErrRespCtrl(pub u32);

impl TcmErrRespCtrl {
    pub const fn tcm_err_resp_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tcm_err_resp_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2MemRefresh(pub u32);

impl L2MemRefresh {
    pub const fn reg_l2_mem_unit0_refersh_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_l2_mem_unit0_refersh_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_l2_mem_unit1_refersh_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_l2_mem_unit1_refersh_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_l2_mem_unit2_refersh_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_l2_mem_unit2_refersh_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_l2_mem_unit3_refersh_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_l2_mem_unit3_refersh_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_l2_mem_unit4_refersh_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_l2_mem_unit4_refersh_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_l2_mem_unit5_refersh_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_reg_l2_mem_unit5_refersh_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn reg_l2_mem_refersh_cnt_reset(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_reg_l2_mem_refersh_cnt_reset(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn reg_l2_mem_unit0_refresh_done(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn reg_l2_mem_unit1_refresh_done(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn reg_l2_mem_unit2_refresh_done(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn reg_l2_mem_unit3_refresh_done(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn reg_l2_mem_unit4_refresh_done(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn reg_l2_mem_unit5_refresh_done(self) -> bool { get(self.0, 12, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TcmInit(pub u32);

impl TcmInit {
    pub const fn reg_tcm_init_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_tcm_init_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_tcm_init_cnt_reset(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_tcm_init_cnt_reset(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_tcm_init_done(self) -> bool { get(self.0, 2, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TcmParityCheckCtrl(pub u32);

impl TcmParityCheckCtrl {
    pub const fn tcm_parity_check_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tcm_parity_check_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DesignForVerification(pub u32);

impl DesignForVerification {
    pub const fn dfv(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_dfv(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramFlashAddrInterchange(pub u32);

impl PsramFlashAddrInterchange {
    pub const fn psram_flash_addr_interchange_cpu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_psram_flash_addr_interchange_cpu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn psram_flash_addr_interchange_dma(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_psram_flash_addr_interchange_dma(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ahb2axiBrespErrIntRaw(pub u32);

impl Ahb2axiBrespErrIntRaw {
    pub const fn cpu_icm_h2x_bresp_err_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cpu_icm_h2x_bresp_err_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ahb2axiBrespErrIntSt(pub u32);

impl Ahb2axiBrespErrIntSt {
    pub const fn cpu_icm_h2x_bresp_err_int_st(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ahb2axiBrespErrIntEna(pub u32);

impl Ahb2axiBrespErrIntEna {
    pub const fn cpu_icm_h2x_bresp_err_int_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_cpu_icm_h2x_bresp_err_int_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ahb2axiBrespErrIntClr(pub u32);

impl Ahb2axiBrespErrIntClr {
    pub const fn set_cpu_icm_h2x_bresp_err_int_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2MemErrRespCtrl(pub u32);

impl L2MemErrRespCtrl {
    pub const fn l2_mem_err_resp_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l2_mem_err_resp_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2MemAhbBufferCtrl(pub u32);

impl L2MemAhbBufferCtrl {
    pub const fn l2_mem_ahb_wrbuffer_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l2_mem_ahb_wrbuffer_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l2_mem_ahb_rdbuffer_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l2_mem_ahb_rdbuffer_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreDmactiveLpcore(pub u32);

impl CoreDmactiveLpcore {
    pub const fn core_dmactive_lpcore(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreErrRespDis(pub u32);

impl CoreErrRespDis {
    pub const fn core_err_resp_dis(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_core_err_resp_dis(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreTimeoutIntRaw(pub u32);

impl CoreTimeoutIntRaw {
    pub const fn core0_ahb_timeout_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_core0_ahb_timeout_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn core1_ahb_timeout_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_core1_ahb_timeout_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn core0_ibus_timeout_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_core0_ibus_timeout_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn core1_ibus_timeout_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_core1_ibus_timeout_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0_dbus_timeout_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0_dbus_timeout_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1_dbus_timeout_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1_dbus_timeout_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreTimeoutIntSt(pub u32);

impl CoreTimeoutIntSt {
    pub const fn core0_ahb_timeout_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn core1_ahb_timeout_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn core0_ibus_timeout_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn core1_ibus_timeout_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn core0_dbus_timeout_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn core1_dbus_timeout_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreTimeoutIntEna(pub u32);

impl CoreTimeoutIntEna {
    pub const fn core0_ahb_timeout_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_core0_ahb_timeout_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn core1_ahb_timeout_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_core1_ahb_timeout_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn core0_ibus_timeout_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_core0_ibus_timeout_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn core1_ibus_timeout_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_core1_ibus_timeout_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0_dbus_timeout_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0_dbus_timeout_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1_dbus_timeout_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1_dbus_timeout_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreTimeoutIntClr(pub u32);

impl CoreTimeoutIntClr {
    pub const fn set_core0_ahb_timeout_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_core1_ahb_timeout_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_core0_ibus_timeout_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_core1_ibus_timeout_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_core0_dbus_timeout_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_core1_dbus_timeout_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioOHysCtrl0(pub u32);

impl GpioOHysCtrl0 {
    pub const fn reg_gpio_0_hys_low(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_reg_gpio_0_hys_low(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioOHysCtrl1(pub u32);

impl GpioOHysCtrl1 {
    pub const fn reg_gpio_0_hys_high(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_reg_gpio_0_hys_high(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RsaPdCtrl(pub u32);

impl RsaPdCtrl {
    pub const fn rsa_mem_force_pd(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rsa_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rsa_mem_force_pu(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rsa_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rsa_mem_pd(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rsa_mem_pd(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EccPdCtrl(pub u32);

impl EccPdCtrl {
    pub const fn ecc_mem_force_pd(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ecc_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ecc_mem_force_pu(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ecc_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ecc_mem_pd(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ecc_mem_pd(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RngCfg(pub u32);

impl RngCfg {
    pub const fn rng_sample_enable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rng_sample_enable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rng_chain_clk_div_num(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_rng_chain_clk_div_num(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn rng_sample_cnt(self) -> u32 { get(self.0, 24, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UartPdCtrl(pub u32);

impl UartPdCtrl {
    pub const fn uart_mem_force_pd(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_uart_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn uart_mem_force_pu(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_uart_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriMemClkForceOn(pub u32);

impl PeriMemClkForceOn {
    pub const fn rmt_mem_clk_force_on(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rmt_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn bitscrambler_tx_mem_clk_force_on(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_bitscrambler_tx_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn bitscrambler_rx_mem_clk_force_on(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_bitscrambler_rx_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gdma_mem_clk_force_on(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gdma_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

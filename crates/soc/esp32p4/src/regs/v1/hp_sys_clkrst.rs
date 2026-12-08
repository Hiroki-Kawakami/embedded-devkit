/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/hp_sys_clkrst_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct HpSysClkrst {
    address: usize,
}

impl HpSysClkrst {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn clk_en0(self) -> Reg<ClkEn0, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn root_clk_ctrl0(self) -> Reg<RootClkCtrl0, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn root_clk_ctrl1(self) -> Reg<RootClkCtrl1, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn root_clk_ctrl2(self) -> Reg<RootClkCtrl2, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn root_clk_ctrl3(self) -> Reg<RootClkCtrl3, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn soc_clk_ctrl0(self) -> Reg<SocClkCtrl0, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn soc_clk_ctrl1(self) -> Reg<SocClkCtrl1, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn soc_clk_ctrl2(self) -> Reg<SocClkCtrl2, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn soc_clk_ctrl3(self) -> Reg<SocClkCtrl3, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn ref_clk_ctrl0(self) -> Reg<RefClkCtrl0, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn ref_clk_ctrl1(self) -> Reg<RefClkCtrl1, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn ref_clk_ctrl2(self) -> Reg<RefClkCtrl2, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn peri_clk_ctrl00(self) -> Reg<PeriClkCtrl00, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn peri_clk_ctrl01(self) -> Reg<PeriClkCtrl01, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn peri_clk_ctrl02(self) -> Reg<PeriClkCtrl02, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn peri_clk_ctrl03(self) -> Reg<PeriClkCtrl03, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn peri_clk_ctrl10(self) -> Reg<PeriClkCtrl10, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn peri_clk_ctrl11(self) -> Reg<PeriClkCtrl11, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn peri_clk_ctrl12(self) -> Reg<PeriClkCtrl12, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn peri_clk_ctrl13(self) -> Reg<PeriClkCtrl13, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn peri_clk_ctrl14(self) -> Reg<PeriClkCtrl14, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn peri_clk_ctrl15(self) -> Reg<PeriClkCtrl15, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn peri_clk_ctrl16(self) -> Reg<PeriClkCtrl16, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn peri_clk_ctrl17(self) -> Reg<PeriClkCtrl17, RW> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn peri_clk_ctrl18(self) -> Reg<PeriClkCtrl18, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn peri_clk_ctrl19(self) -> Reg<PeriClkCtrl19, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn peri_clk_ctrl110(self) -> Reg<PeriClkCtrl110, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn peri_clk_ctrl111(self) -> Reg<PeriClkCtrl111, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn peri_clk_ctrl112(self) -> Reg<PeriClkCtrl112, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn peri_clk_ctrl113(self) -> Reg<PeriClkCtrl113, RW> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn peri_clk_ctrl114(self) -> Reg<PeriClkCtrl114, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn peri_clk_ctrl115(self) -> Reg<PeriClkCtrl115, RW> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn peri_clk_ctrl116(self) -> Reg<PeriClkCtrl116, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn peri_clk_ctrl117(self) -> Reg<PeriClkCtrl117, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn peri_clk_ctrl118(self) -> Reg<PeriClkCtrl118, RW> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn peri_clk_ctrl119(self) -> Reg<PeriClkCtrl119, RW> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn peri_clk_ctrl120(self) -> Reg<PeriClkCtrl120, RW> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn peri_clk_ctrl20(self) -> Reg<PeriClkCtrl20, RW> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn peri_clk_ctrl21(self) -> Reg<PeriClkCtrl21, RW> { unsafe { Reg::new(self.address + 0x98) } }
    pub const fn peri_clk_ctrl22(self) -> Reg<PeriClkCtrl22, RW> { unsafe { Reg::new(self.address + 0x9c) } }
    pub const fn peri_clk_ctrl23(self) -> Reg<PeriClkCtrl23, RW> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn peri_clk_ctrl24(self) -> Reg<PeriClkCtrl24, RW> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn peri_clk_ctrl25(self) -> Reg<PeriClkCtrl25, RW> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn peri_clk_ctrl26(self) -> Reg<PeriClkCtrl26, RW> { unsafe { Reg::new(self.address + 0xac) } }
    pub const fn peri_clk_ctrl27(self) -> Reg<PeriClkCtrl27, RW> { unsafe { Reg::new(self.address + 0xb0) } }
    pub const fn clk_force_on_ctrl0(self) -> Reg<ClkForceOnCtrl0, RW> { unsafe { Reg::new(self.address + 0xb4) } }
    pub const fn dpa_ctrl0(self) -> Reg<DpaCtrl0, RW> { unsafe { Reg::new(self.address + 0xb8) } }
    pub const fn ana_pll_ctrl0(self) -> Reg<AnaPllCtrl0, RW> { unsafe { Reg::new(self.address + 0xbc) } }
    pub const fn hp_rst_en0(self) -> Reg<HpRstEn0, RW> { unsafe { Reg::new(self.address + 0xc0) } }
    pub const fn hp_rst_en1(self) -> Reg<HpRstEn1, RW> { unsafe { Reg::new(self.address + 0xc4) } }
    pub const fn hp_rst_en2(self) -> Reg<HpRstEn2, RW> { unsafe { Reg::new(self.address + 0xc8) } }
    pub const fn hp_force_norst0(self) -> Reg<HpForceNorst0, RW> { unsafe { Reg::new(self.address + 0xcc) } }
    pub const fn hp_force_norst1(self) -> Reg<HpForceNorst1, RW> { unsafe { Reg::new(self.address + 0xd0) } }
    pub const fn hpwdt_core_rst_ctrl0(self, n: usize) -> Reg<HpwdtCoreRstCtrl0, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xd4 + n * 0x4) } }
    pub const fn cpu_src_freq0(self) -> Reg<CpuSrcFreq0, R> { unsafe { Reg::new(self.address + 0xdc) } }
    pub const fn cpu_clk_status0(self) -> Reg<CpuClkStatus0, R> { unsafe { Reg::new(self.address + 0xe0) } }
    pub const fn dbg_clk_ctrl0(self) -> Reg<DbgClkCtrl0, RW> { unsafe { Reg::new(self.address + 0xe4) } }
    pub const fn dbg_clk_ctrl1(self) -> Reg<DbgClkCtrl1, RW> { unsafe { Reg::new(self.address + 0xe8) } }
    pub const fn hpcore_wdt_reset_source0(self) -> Reg<HpcoreWdtResetSource0, RW> { unsafe { Reg::new(self.address + 0xec) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkEn0(pub u32);

impl ClkEn0 {
    pub const fn reg_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RootClkCtrl0(pub u32);

impl RootClkCtrl0 {
    pub const fn reg_cpuicm_delay_num(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_cpuicm_delay_num(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn set_reg_soc_clk_div_update(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_cpu_clk_div_num(self) -> u32 { get(self.0, 5, 8) }
    pub const fn set_reg_cpu_clk_div_num(&mut self, value: u32) { set(&mut self.0, 5, 8, value) }
    pub const fn reg_cpu_clk_div_numerator(self) -> u32 { get(self.0, 13, 8) }
    pub const fn set_reg_cpu_clk_div_numerator(&mut self, value: u32) { set(&mut self.0, 13, 8, value) }
    pub const fn reg_cpu_clk_div_denominator(self) -> u32 { get(self.0, 21, 8) }
    pub const fn set_reg_cpu_clk_div_denominator(&mut self, value: u32) { set(&mut self.0, 21, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RootClkCtrl1(pub u32);

impl RootClkCtrl1 {
    pub const fn reg_mem_clk_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_mem_clk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_mem_clk_div_numerator(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_reg_mem_clk_div_numerator(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn reg_mem_clk_div_denominator(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_mem_clk_div_denominator(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn reg_sys_clk_div_num(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_reg_sys_clk_div_num(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RootClkCtrl2(pub u32);

impl RootClkCtrl2 {
    pub const fn reg_sys_clk_div_numerator(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_sys_clk_div_numerator(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_sys_clk_div_denominator(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_reg_sys_clk_div_denominator(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn reg_apb_clk_div_num(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_apb_clk_div_num(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn reg_apb_clk_div_numerator(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_reg_apb_clk_div_numerator(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RootClkCtrl3(pub u32);

impl RootClkCtrl3 {
    pub const fn reg_apb_clk_div_denominator(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_apb_clk_div_denominator(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SocClkCtrl0(pub u32);

impl SocClkCtrl0 {
    pub const fn reg_core0_clic_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_core0_clic_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_core1_clic_clk_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_core1_clic_clk_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_misc_cpu_clk_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_misc_cpu_clk_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_core0_cpu_clk_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_core0_cpu_clk_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_core1_cpu_clk_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_core1_cpu_clk_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_tcm_cpu_clk_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_reg_tcm_cpu_clk_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn reg_busmon_cpu_clk_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_reg_busmon_cpu_clk_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn reg_l1cache_cpu_clk_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_reg_l1cache_cpu_clk_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn reg_l1cache_d_cpu_clk_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_l1cache_d_cpu_clk_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_l1cache_i0_cpu_clk_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_l1cache_i0_cpu_clk_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_l1cache_i1_cpu_clk_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_l1cache_i1_cpu_clk_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_trace_cpu_clk_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_trace_cpu_clk_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_icm_cpu_clk_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_reg_icm_cpu_clk_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn reg_gdma_cpu_clk_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_reg_gdma_cpu_clk_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn reg_vpu_cpu_clk_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_reg_vpu_cpu_clk_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn reg_l1cache_mem_clk_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_reg_l1cache_mem_clk_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn reg_l1cache_d_mem_clk_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_reg_l1cache_d_mem_clk_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn reg_l1cache_i0_mem_clk_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_reg_l1cache_i0_mem_clk_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn reg_l1cache_i1_mem_clk_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_reg_l1cache_i1_mem_clk_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn reg_l2cache_mem_clk_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_reg_l2cache_mem_clk_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn reg_l2mem_mem_clk_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_reg_l2mem_mem_clk_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn reg_l2memmon_mem_clk_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_reg_l2memmon_mem_clk_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn reg_icm_mem_clk_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_reg_icm_mem_clk_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn reg_misc_sys_clk_en(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_reg_misc_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn reg_trace_sys_clk_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_reg_trace_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn reg_l2cache_sys_clk_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_reg_l2cache_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn reg_l2mem_sys_clk_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_reg_l2mem_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn reg_l2memmon_sys_clk_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_reg_l2memmon_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn reg_tcmmon_sys_clk_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_reg_tcmmon_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn reg_icm_sys_clk_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_reg_icm_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn reg_flash_sys_clk_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_reg_flash_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn reg_psram_sys_clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_reg_psram_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SocClkCtrl1(pub u32);

impl SocClkCtrl1 {
    pub const fn reg_gpspi2_sys_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_gpspi2_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_gpspi3_sys_clk_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_gpspi3_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_regdma_sys_clk_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_regdma_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_ahb_pdma_sys_clk_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_ahb_pdma_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_axi_pdma_sys_clk_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_axi_pdma_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_gdma_sys_clk_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_reg_gdma_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn reg_dma2d_sys_clk_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_reg_dma2d_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn reg_vpu_sys_clk_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_reg_vpu_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn reg_jpeg_sys_clk_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_jpeg_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_ppa_sys_clk_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_ppa_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_csi_brg_sys_clk_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_csi_brg_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_csi_host_sys_clk_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_csi_host_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_dsi_sys_clk_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_reg_dsi_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn reg_emac_sys_clk_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_reg_emac_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn reg_sdmmc_sys_clk_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_reg_sdmmc_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn reg_usb_otg11_sys_clk_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_reg_usb_otg11_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn reg_usb_otg20_sys_clk_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_reg_usb_otg20_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn reg_uhci_sys_clk_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_reg_uhci_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn reg_uart0_sys_clk_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_reg_uart0_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn reg_uart1_sys_clk_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_reg_uart1_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn reg_uart2_sys_clk_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_reg_uart2_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn reg_uart3_sys_clk_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_reg_uart3_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn reg_uart4_sys_clk_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_reg_uart4_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn reg_parlio_sys_clk_en(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_reg_parlio_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn reg_etm_sys_clk_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_reg_etm_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn reg_pvt_sys_clk_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_reg_pvt_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn reg_crypto_sys_clk_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_reg_crypto_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn reg_key_manager_sys_clk_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_reg_key_manager_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn reg_bitscrambler_sys_clk_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_reg_bitscrambler_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn reg_bitscrambler_rx_sys_clk_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_reg_bitscrambler_rx_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn reg_bitscrambler_tx_sys_clk_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_reg_bitscrambler_tx_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn reg_h264_sys_clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_reg_h264_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SocClkCtrl2(pub u32);

impl SocClkCtrl2 {
    pub const fn reg_rmt_sys_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_rmt_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_hp_clkrst_apb_clk_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_hp_clkrst_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_sysreg_apb_clk_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_sysreg_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_icm_apb_clk_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_icm_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_intrmtx_apb_clk_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_intrmtx_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_adc_apb_clk_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_reg_adc_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn reg_uhci_apb_clk_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_reg_uhci_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn reg_uart0_apb_clk_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_reg_uart0_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn reg_uart1_apb_clk_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_uart1_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_uart2_apb_clk_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_uart2_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_uart3_apb_clk_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_uart3_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_uart4_apb_clk_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_uart4_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_i2c0_apb_clk_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_reg_i2c0_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn reg_i2c1_apb_clk_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_reg_i2c1_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn reg_i2s0_apb_clk_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_reg_i2s0_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn reg_i2s1_apb_clk_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_reg_i2s1_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn reg_i2s2_apb_clk_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_reg_i2s2_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn reg_i3c_mst_apb_clk_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_reg_i3c_mst_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn reg_i3c_slv_apb_clk_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_reg_i3c_slv_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn reg_gpspi2_apb_clk_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_reg_gpspi2_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn reg_gpspi3_apb_clk_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_reg_gpspi3_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn reg_timergrp0_apb_clk_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_reg_timergrp0_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn reg_timergrp1_apb_clk_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_reg_timergrp1_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn reg_systimer_apb_clk_en(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_reg_systimer_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn reg_twai0_apb_clk_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_reg_twai0_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn reg_twai1_apb_clk_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_reg_twai1_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn reg_twai2_apb_clk_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_reg_twai2_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn reg_mcpwm0_apb_clk_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_reg_mcpwm0_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn reg_mcpwm1_apb_clk_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_reg_mcpwm1_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn reg_usb_device_apb_clk_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_reg_usb_device_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn reg_pcnt_apb_clk_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_reg_pcnt_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn reg_parlio_apb_clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_reg_parlio_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SocClkCtrl3(pub u32);

impl SocClkCtrl3 {
    pub const fn reg_ledc_apb_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_ledc_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_lcdcam_apb_clk_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_lcdcam_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_etm_apb_clk_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_etm_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_iomux_apb_clk_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_iomux_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RefClkCtrl0(pub u32);

impl RefClkCtrl0 {
    pub const fn reg_ref_50m_clk_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_ref_50m_clk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_ref_25m_clk_div_num(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_reg_ref_25m_clk_div_num(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn reg_ref_240m_clk_div_num(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_ref_240m_clk_div_num(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn reg_ref_160m_clk_div_num(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_reg_ref_160m_clk_div_num(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RefClkCtrl1(pub u32);

impl RefClkCtrl1 {
    pub const fn reg_ref_120m_clk_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_ref_120m_clk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_ref_80m_clk_div_num(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_reg_ref_80m_clk_div_num(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn reg_ref_20m_clk_div_num(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_ref_20m_clk_div_num(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn reg_tm_400m_clk_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_reg_tm_400m_clk_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn reg_tm_200m_clk_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_reg_tm_200m_clk_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn reg_tm_100m_clk_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_reg_tm_100m_clk_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn reg_ref_50m_clk_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_reg_ref_50m_clk_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn reg_ref_25m_clk_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_reg_ref_25m_clk_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn reg_tm_480m_clk_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_reg_tm_480m_clk_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn reg_ref_240m_clk_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_reg_ref_240m_clk_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn reg_tm_240m_clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_reg_tm_240m_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RefClkCtrl2(pub u32);

impl RefClkCtrl2 {
    pub const fn reg_ref_160m_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_ref_160m_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_tm_160m_clk_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_tm_160m_clk_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_ref_120m_clk_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_ref_120m_clk_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_tm_120m_clk_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_tm_120m_clk_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_ref_80m_clk_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_ref_80m_clk_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_tm_80m_clk_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_reg_tm_80m_clk_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn reg_tm_60m_clk_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_reg_tm_60m_clk_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn reg_tm_48m_clk_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_reg_tm_48m_clk_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn reg_ref_20m_clk_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_ref_20m_clk_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_tm_20m_clk_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_tm_20m_clk_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl00(pub u32);

impl PeriClkCtrl00 {
    pub const fn reg_flash_clk_src_sel(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_reg_flash_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn reg_flash_pll_clk_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_flash_pll_clk_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_flash_core_clk_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_flash_core_clk_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_flash_core_clk_div_num(self) -> u32 { get(self.0, 4, 8) }
    pub const fn set_reg_flash_core_clk_div_num(&mut self, value: u32) { set(&mut self.0, 4, 8, value) }
    pub const fn reg_psram_clk_src_sel(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_psram_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn reg_psram_pll_clk_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_reg_psram_pll_clk_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn reg_psram_core_clk_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_reg_psram_core_clk_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn reg_psram_core_clk_div_num(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_psram_core_clk_div_num(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn reg_pad_emac_ref_clk_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_reg_pad_emac_ref_clk_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn reg_emac_rmii_clk_src_sel(self) -> u32 { get(self.0, 25, 2) }
    pub const fn set_reg_emac_rmii_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 25, 2, value) }
    pub const fn reg_emac_rmii_clk_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_reg_emac_rmii_clk_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn reg_emac_rx_clk_src_sel(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_reg_emac_rx_clk_src_sel(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn reg_emac_rx_clk_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_reg_emac_rx_clk_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl01(pub u32);

impl PeriClkCtrl01 {
    pub const fn reg_emac_rx_clk_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_emac_rx_clk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_emac_tx_clk_src_sel(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_emac_tx_clk_src_sel(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_emac_tx_clk_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_emac_tx_clk_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_emac_tx_clk_div_num(self) -> u32 { get(self.0, 10, 8) }
    pub const fn set_reg_emac_tx_clk_div_num(&mut self, value: u32) { set(&mut self.0, 10, 8, value) }
    pub const fn reg_emac_ptp_ref_clk_src_sel(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_reg_emac_ptp_ref_clk_src_sel(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn reg_emac_ptp_ref_clk_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_reg_emac_ptp_ref_clk_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn reg_emac_unused0_clk_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_reg_emac_unused0_clk_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn reg_emac_unused1_clk_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_reg_emac_unused1_clk_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn reg_sdio_hs_mode(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_reg_sdio_hs_mode(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn reg_sdio_ls_clk_src_sel(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_reg_sdio_ls_clk_src_sel(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn reg_sdio_ls_clk_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_reg_sdio_ls_clk_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl02(pub u32);

impl PeriClkCtrl02 {
    pub const fn reg_sdio_ls_clk_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_sdio_ls_clk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn set_reg_sdio_ls_clk_edge_cfg_update(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_sdio_ls_clk_edge_l(self) -> u32 { get(self.0, 9, 4) }
    pub const fn set_reg_sdio_ls_clk_edge_l(&mut self, value: u32) { set(&mut self.0, 9, 4, value) }
    pub const fn reg_sdio_ls_clk_edge_h(self) -> u32 { get(self.0, 13, 4) }
    pub const fn set_reg_sdio_ls_clk_edge_h(&mut self, value: u32) { set(&mut self.0, 13, 4, value) }
    pub const fn reg_sdio_ls_clk_edge_n(self) -> u32 { get(self.0, 17, 4) }
    pub const fn set_reg_sdio_ls_clk_edge_n(&mut self, value: u32) { set(&mut self.0, 17, 4, value) }
    pub const fn reg_sdio_ls_slf_clk_edge_sel(self) -> u32 { get(self.0, 21, 2) }
    pub const fn set_reg_sdio_ls_slf_clk_edge_sel(&mut self, value: u32) { set(&mut self.0, 21, 2, value) }
    pub const fn reg_sdio_ls_drv_clk_edge_sel(self) -> u32 { get(self.0, 23, 2) }
    pub const fn set_reg_sdio_ls_drv_clk_edge_sel(&mut self, value: u32) { set(&mut self.0, 23, 2, value) }
    pub const fn reg_sdio_ls_sam_clk_edge_sel(self) -> u32 { get(self.0, 25, 2) }
    pub const fn set_reg_sdio_ls_sam_clk_edge_sel(&mut self, value: u32) { set(&mut self.0, 25, 2, value) }
    pub const fn reg_sdio_ls_slf_clk_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_reg_sdio_ls_slf_clk_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn reg_sdio_ls_drv_clk_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_reg_sdio_ls_drv_clk_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn reg_sdio_ls_sam_clk_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_reg_sdio_ls_sam_clk_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn reg_mipi_dsi_dphy_clk_src_sel(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_reg_mipi_dsi_dphy_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl03(pub u32);

impl PeriClkCtrl03 {
    pub const fn reg_mipi_dsi_dphy_cfg_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_mipi_dsi_dphy_cfg_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_mipi_dsi_dphy_pll_refclk_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_mipi_dsi_dphy_pll_refclk_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_mipi_csi_dphy_clk_src_sel(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_reg_mipi_csi_dphy_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn reg_mipi_csi_dphy_cfg_clk_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_mipi_csi_dphy_cfg_clk_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_mipi_dsi_dpiclk_src_sel(self) -> u32 { get(self.0, 5, 2) }
    pub const fn set_reg_mipi_dsi_dpiclk_src_sel(&mut self, value: u32) { set(&mut self.0, 5, 2, value) }
    pub const fn reg_mipi_dsi_dpiclk_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_reg_mipi_dsi_dpiclk_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn reg_mipi_dsi_dpiclk_div_num(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_reg_mipi_dsi_dpiclk_div_num(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl10(pub u32);

impl PeriClkCtrl10 {
    pub const fn reg_i2c0_clk_src_sel(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_i2c0_clk_src_sel(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_i2c0_clk_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_i2c0_clk_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_i2c0_clk_div_num(self) -> u32 { get(self.0, 2, 8) }
    pub const fn set_reg_i2c0_clk_div_num(&mut self, value: u32) { set(&mut self.0, 2, 8, value) }
    pub const fn reg_i2c0_clk_div_numerator(self) -> u32 { get(self.0, 10, 8) }
    pub const fn set_reg_i2c0_clk_div_numerator(&mut self, value: u32) { set(&mut self.0, 10, 8, value) }
    pub const fn reg_i2c0_clk_div_denominator(self) -> u32 { get(self.0, 18, 8) }
    pub const fn set_reg_i2c0_clk_div_denominator(&mut self, value: u32) { set(&mut self.0, 18, 8, value) }
    pub const fn reg_i2c1_clk_src_sel(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_reg_i2c1_clk_src_sel(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn reg_i2c1_clk_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_reg_i2c1_clk_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl11(pub u32);

impl PeriClkCtrl11 {
    pub const fn reg_i2c1_clk_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_i2c1_clk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_i2c1_clk_div_numerator(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_reg_i2c1_clk_div_numerator(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn reg_i2c1_clk_div_denominator(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_i2c1_clk_div_denominator(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn reg_i2s0_rx_clk_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_reg_i2s0_rx_clk_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn reg_i2s0_rx_clk_src_sel(self) -> u32 { get(self.0, 25, 2) }
    pub const fn set_reg_i2s0_rx_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 25, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl12(pub u32);

impl PeriClkCtrl12 {
    pub const fn reg_i2s0_rx_div_n(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_i2s0_rx_div_n(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_i2s0_rx_div_x(self) -> u32 { get(self.0, 8, 9) }
    pub const fn set_reg_i2s0_rx_div_x(&mut self, value: u32) { set(&mut self.0, 8, 9, value) }
    pub const fn reg_i2s0_rx_div_y(self) -> u32 { get(self.0, 17, 9) }
    pub const fn set_reg_i2s0_rx_div_y(&mut self, value: u32) { set(&mut self.0, 17, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl13(pub u32);

impl PeriClkCtrl13 {
    pub const fn reg_i2s0_rx_div_z(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_reg_i2s0_rx_div_z(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn reg_i2s0_rx_div_yn1(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_i2s0_rx_div_yn1(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_i2s0_tx_clk_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_i2s0_tx_clk_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_i2s0_tx_clk_src_sel(self) -> u32 { get(self.0, 11, 2) }
    pub const fn set_reg_i2s0_tx_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 11, 2, value) }
    pub const fn reg_i2s0_tx_div_n(self) -> u32 { get(self.0, 13, 8) }
    pub const fn set_reg_i2s0_tx_div_n(&mut self, value: u32) { set(&mut self.0, 13, 8, value) }
    pub const fn reg_i2s0_tx_div_x(self) -> u32 { get(self.0, 21, 9) }
    pub const fn set_reg_i2s0_tx_div_x(&mut self, value: u32) { set(&mut self.0, 21, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl14(pub u32);

impl PeriClkCtrl14 {
    pub const fn reg_i2s0_tx_div_y(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_reg_i2s0_tx_div_y(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn reg_i2s0_tx_div_z(self) -> u32 { get(self.0, 9, 9) }
    pub const fn set_reg_i2s0_tx_div_z(&mut self, value: u32) { set(&mut self.0, 9, 9, value) }
    pub const fn reg_i2s0_tx_div_yn1(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_reg_i2s0_tx_div_yn1(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn reg_i2s0_mst_clk_sel(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_reg_i2s0_mst_clk_sel(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn reg_i2s1_rx_clk_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_reg_i2s1_rx_clk_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn reg_i2s1_rx_clk_src_sel(self) -> u32 { get(self.0, 21, 2) }
    pub const fn set_reg_i2s1_rx_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 21, 2, value) }
    pub const fn reg_i2s1_rx_div_n(self) -> u32 { get(self.0, 23, 8) }
    pub const fn set_reg_i2s1_rx_div_n(&mut self, value: u32) { set(&mut self.0, 23, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl15(pub u32);

impl PeriClkCtrl15 {
    pub const fn reg_i2s1_rx_div_x(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_reg_i2s1_rx_div_x(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn reg_i2s1_rx_div_y(self) -> u32 { get(self.0, 9, 9) }
    pub const fn set_reg_i2s1_rx_div_y(&mut self, value: u32) { set(&mut self.0, 9, 9, value) }
    pub const fn reg_i2s1_rx_div_z(self) -> u32 { get(self.0, 18, 9) }
    pub const fn set_reg_i2s1_rx_div_z(&mut self, value: u32) { set(&mut self.0, 18, 9, value) }
    pub const fn reg_i2s1_rx_div_yn1(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_reg_i2s1_rx_div_yn1(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn reg_i2s1_tx_clk_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_reg_i2s1_tx_clk_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn reg_i2s1_tx_clk_src_sel(self) -> u32 { get(self.0, 29, 2) }
    pub const fn set_reg_i2s1_tx_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 29, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl16(pub u32);

impl PeriClkCtrl16 {
    pub const fn reg_i2s1_tx_div_n(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_i2s1_tx_div_n(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_i2s1_tx_div_x(self) -> u32 { get(self.0, 8, 9) }
    pub const fn set_reg_i2s1_tx_div_x(&mut self, value: u32) { set(&mut self.0, 8, 9, value) }
    pub const fn reg_i2s1_tx_div_y(self) -> u32 { get(self.0, 17, 9) }
    pub const fn set_reg_i2s1_tx_div_y(&mut self, value: u32) { set(&mut self.0, 17, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl17(pub u32);

impl PeriClkCtrl17 {
    pub const fn reg_i2s1_tx_div_z(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_reg_i2s1_tx_div_z(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn reg_i2s1_tx_div_yn1(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_i2s1_tx_div_yn1(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_i2s1_mst_clk_sel(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_i2s1_mst_clk_sel(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_i2s2_rx_clk_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_i2s2_rx_clk_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_i2s2_rx_clk_src_sel(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_i2s2_rx_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn reg_i2s2_rx_div_n(self) -> u32 { get(self.0, 14, 8) }
    pub const fn set_reg_i2s2_rx_div_n(&mut self, value: u32) { set(&mut self.0, 14, 8, value) }
    pub const fn reg_i2s2_rx_div_x(self) -> u32 { get(self.0, 22, 9) }
    pub const fn set_reg_i2s2_rx_div_x(&mut self, value: u32) { set(&mut self.0, 22, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl18(pub u32);

impl PeriClkCtrl18 {
    pub const fn reg_i2s2_rx_div_y(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_reg_i2s2_rx_div_y(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn reg_i2s2_rx_div_z(self) -> u32 { get(self.0, 9, 9) }
    pub const fn set_reg_i2s2_rx_div_z(&mut self, value: u32) { set(&mut self.0, 9, 9, value) }
    pub const fn reg_i2s2_rx_div_yn1(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_reg_i2s2_rx_div_yn1(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn reg_i2s2_tx_clk_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_reg_i2s2_tx_clk_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn reg_i2s2_tx_clk_src_sel(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_reg_i2s2_tx_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn reg_i2s2_tx_div_n(self) -> u32 { get(self.0, 22, 8) }
    pub const fn set_reg_i2s2_tx_div_n(&mut self, value: u32) { set(&mut self.0, 22, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl19(pub u32);

impl PeriClkCtrl19 {
    pub const fn reg_i2s2_tx_div_x(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_reg_i2s2_tx_div_x(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn reg_i2s2_tx_div_y(self) -> u32 { get(self.0, 9, 9) }
    pub const fn set_reg_i2s2_tx_div_y(&mut self, value: u32) { set(&mut self.0, 9, 9, value) }
    pub const fn reg_i2s2_tx_div_z(self) -> u32 { get(self.0, 18, 9) }
    pub const fn set_reg_i2s2_tx_div_z(&mut self, value: u32) { set(&mut self.0, 18, 9, value) }
    pub const fn reg_i2s2_tx_div_yn1(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_reg_i2s2_tx_div_yn1(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn reg_i2s2_mst_clk_sel(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_reg_i2s2_mst_clk_sel(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn reg_lcd_clk_src_sel(self) -> u32 { get(self.0, 29, 2) }
    pub const fn set_reg_lcd_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 29, 2, value) }
    pub const fn reg_lcd_clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_reg_lcd_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl110(pub u32);

impl PeriClkCtrl110 {
    pub const fn reg_lcd_clk_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_lcd_clk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_lcd_clk_div_numerator(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_reg_lcd_clk_div_numerator(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn reg_lcd_clk_div_denominator(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_lcd_clk_div_denominator(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn reg_uart0_clk_src_sel(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_reg_uart0_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
    pub const fn reg_uart0_clk_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_reg_uart0_clk_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl111(pub u32);

impl PeriClkCtrl111 {
    pub const fn reg_uart0_sclk_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_uart0_sclk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_uart0_sclk_div_numerator(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_reg_uart0_sclk_div_numerator(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn reg_uart0_sclk_div_denominator(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_uart0_sclk_div_denominator(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn reg_uart1_clk_src_sel(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_reg_uart1_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
    pub const fn reg_uart1_clk_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_reg_uart1_clk_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl112(pub u32);

impl PeriClkCtrl112 {
    pub const fn reg_uart1_sclk_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_uart1_sclk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_uart1_sclk_div_numerator(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_reg_uart1_sclk_div_numerator(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn reg_uart1_sclk_div_denominator(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_uart1_sclk_div_denominator(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn reg_uart2_clk_src_sel(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_reg_uart2_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
    pub const fn reg_uart2_clk_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_reg_uart2_clk_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl113(pub u32);

impl PeriClkCtrl113 {
    pub const fn reg_uart2_sclk_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_uart2_sclk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_uart2_sclk_div_numerator(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_reg_uart2_sclk_div_numerator(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn reg_uart2_sclk_div_denominator(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_uart2_sclk_div_denominator(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn reg_uart3_clk_src_sel(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_reg_uart3_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
    pub const fn reg_uart3_clk_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_reg_uart3_clk_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl114(pub u32);

impl PeriClkCtrl114 {
    pub const fn reg_uart3_sclk_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_uart3_sclk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_uart3_sclk_div_numerator(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_reg_uart3_sclk_div_numerator(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn reg_uart3_sclk_div_denominator(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_uart3_sclk_div_denominator(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn reg_uart4_clk_src_sel(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_reg_uart4_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
    pub const fn reg_uart4_clk_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_reg_uart4_clk_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl115(pub u32);

impl PeriClkCtrl115 {
    pub const fn reg_uart4_sclk_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_uart4_sclk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_uart4_sclk_div_numerator(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_reg_uart4_sclk_div_numerator(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn reg_uart4_sclk_div_denominator(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_uart4_sclk_div_denominator(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn reg_twai0_clk_src_sel(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_reg_twai0_clk_src_sel(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn reg_twai0_clk_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_reg_twai0_clk_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn reg_twai1_clk_src_sel(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_reg_twai1_clk_src_sel(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn reg_twai1_clk_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_reg_twai1_clk_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn reg_twai2_clk_src_sel(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_reg_twai2_clk_src_sel(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn reg_twai2_clk_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_reg_twai2_clk_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl116(pub u32);

impl PeriClkCtrl116 {
    pub const fn reg_gpspi2_clk_src_sel(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_reg_gpspi2_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn reg_gpspi2_hs_clk_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_gpspi2_hs_clk_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_gpspi2_hs_clk_div_num(self) -> u32 { get(self.0, 4, 8) }
    pub const fn set_reg_gpspi2_hs_clk_div_num(&mut self, value: u32) { set(&mut self.0, 4, 8, value) }
    pub const fn reg_gpspi2_mst_clk_div_num(self) -> u32 { get(self.0, 12, 8) }
    pub const fn set_reg_gpspi2_mst_clk_div_num(&mut self, value: u32) { set(&mut self.0, 12, 8, value) }
    pub const fn reg_gpspi2_mst_clk_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_reg_gpspi2_mst_clk_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn reg_gpspi3_clk_src_sel(self) -> u32 { get(self.0, 21, 3) }
    pub const fn set_reg_gpspi3_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 21, 3, value) }
    pub const fn reg_gpspi3_hs_clk_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_reg_gpspi3_hs_clk_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl117(pub u32);

impl PeriClkCtrl117 {
    pub const fn reg_gpspi3_hs_clk_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_gpspi3_hs_clk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_gpspi3_mst_clk_div_num(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_reg_gpspi3_mst_clk_div_num(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn reg_gpspi3_mst_clk_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_reg_gpspi3_mst_clk_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn reg_parlio_rx_clk_src_sel(self) -> u32 { get(self.0, 17, 2) }
    pub const fn set_reg_parlio_rx_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 17, 2, value) }
    pub const fn reg_parlio_rx_clk_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_reg_parlio_rx_clk_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn reg_parlio_rx_clk_div_num(self) -> u32 { get(self.0, 20, 8) }
    pub const fn set_reg_parlio_rx_clk_div_num(&mut self, value: u32) { set(&mut self.0, 20, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl118(pub u32);

impl PeriClkCtrl118 {
    pub const fn reg_parlio_rx_clk_div_numerator(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_parlio_rx_clk_div_numerator(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_parlio_rx_clk_div_denominator(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_reg_parlio_rx_clk_div_denominator(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn reg_parlio_tx_clk_src_sel(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_reg_parlio_tx_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn reg_parlio_tx_clk_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_reg_parlio_tx_clk_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn reg_parlio_tx_clk_div_num(self) -> u32 { get(self.0, 19, 8) }
    pub const fn set_reg_parlio_tx_clk_div_num(&mut self, value: u32) { set(&mut self.0, 19, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl119(pub u32);

impl PeriClkCtrl119 {
    pub const fn reg_parlio_tx_clk_div_numerator(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_parlio_tx_clk_div_numerator(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_parlio_tx_clk_div_denominator(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_reg_parlio_tx_clk_div_denominator(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn reg_i3c_mst_clk_src_sel(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_reg_i3c_mst_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn reg_i3c_mst_clk_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_reg_i3c_mst_clk_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn reg_i3c_mst_clk_div_num(self) -> u32 { get(self.0, 19, 8) }
    pub const fn set_reg_i3c_mst_clk_div_num(&mut self, value: u32) { set(&mut self.0, 19, 8, value) }
    pub const fn reg_cam_clk_src_sel(self) -> u32 { get(self.0, 27, 2) }
    pub const fn set_reg_cam_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 27, 2, value) }
    pub const fn reg_cam_clk_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_reg_cam_clk_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl120(pub u32);

impl PeriClkCtrl120 {
    pub const fn reg_cam_clk_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_cam_clk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_cam_clk_div_numerator(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_reg_cam_clk_div_numerator(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn reg_cam_clk_div_denominator(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_cam_clk_div_denominator(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl20(pub u32);

impl PeriClkCtrl20 {
    pub const fn reg_mcpwm0_clk_src_sel(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_reg_mcpwm0_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn reg_mcpwm0_clk_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_mcpwm0_clk_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_mcpwm0_clk_div_num(self) -> u32 { get(self.0, 3, 8) }
    pub const fn set_reg_mcpwm0_clk_div_num(&mut self, value: u32) { set(&mut self.0, 3, 8, value) }
    pub const fn reg_mcpwm1_clk_src_sel(self) -> u32 { get(self.0, 11, 2) }
    pub const fn set_reg_mcpwm1_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 11, 2, value) }
    pub const fn reg_mcpwm1_clk_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_reg_mcpwm1_clk_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn reg_mcpwm1_clk_div_num(self) -> u32 { get(self.0, 14, 8) }
    pub const fn set_reg_mcpwm1_clk_div_num(&mut self, value: u32) { set(&mut self.0, 14, 8, value) }
    pub const fn reg_timergrp0_t0_src_sel(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_reg_timergrp0_t0_src_sel(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
    pub const fn reg_timergrp0_t0_clk_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_reg_timergrp0_t0_clk_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn reg_timergrp0_t1_src_sel(self) -> u32 { get(self.0, 25, 2) }
    pub const fn set_reg_timergrp0_t1_src_sel(&mut self, value: u32) { set(&mut self.0, 25, 2, value) }
    pub const fn reg_timergrp0_t1_clk_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_reg_timergrp0_t1_clk_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn reg_timergrp0_wdt_src_sel(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_reg_timergrp0_wdt_src_sel(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
    pub const fn reg_timergrp0_wdt_clk_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_reg_timergrp0_wdt_clk_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn reg_timergrp0_tgrt_clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_reg_timergrp0_tgrt_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl21(pub u32);

impl PeriClkCtrl21 {
    pub const fn reg_timergrp0_tgrt_clk_src_sel(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_timergrp0_tgrt_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_timergrp0_tgrt_clk_div_num(self) -> u32 { get(self.0, 4, 16) }
    pub const fn set_reg_timergrp0_tgrt_clk_div_num(&mut self, value: u32) { set(&mut self.0, 4, 16, value) }
    pub const fn reg_timergrp1_t0_src_sel(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_reg_timergrp1_t0_src_sel(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn reg_timergrp1_t0_clk_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_reg_timergrp1_t0_clk_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn reg_timergrp1_t1_src_sel(self) -> u32 { get(self.0, 23, 2) }
    pub const fn set_reg_timergrp1_t1_src_sel(&mut self, value: u32) { set(&mut self.0, 23, 2, value) }
    pub const fn reg_timergrp1_t1_clk_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_reg_timergrp1_t1_clk_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn reg_timergrp1_wdt_src_sel(self) -> u32 { get(self.0, 26, 2) }
    pub const fn set_reg_timergrp1_wdt_src_sel(&mut self, value: u32) { set(&mut self.0, 26, 2, value) }
    pub const fn reg_timergrp1_wdt_clk_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_reg_timergrp1_wdt_clk_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn reg_systimer_clk_src_sel(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_reg_systimer_clk_src_sel(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn reg_systimer_clk_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_reg_systimer_clk_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl22(pub u32);

impl PeriClkCtrl22 {
    pub const fn reg_ledc_clk_src_sel(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_reg_ledc_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn reg_ledc_clk_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_ledc_clk_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_rmt_clk_src_sel(self) -> u32 { get(self.0, 3, 2) }
    pub const fn set_reg_rmt_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 3, 2, value) }
    pub const fn reg_rmt_clk_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_reg_rmt_clk_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn reg_rmt_clk_div_num(self) -> u32 { get(self.0, 6, 8) }
    pub const fn set_reg_rmt_clk_div_num(&mut self, value: u32) { set(&mut self.0, 6, 8, value) }
    pub const fn reg_rmt_clk_div_numerator(self) -> u32 { get(self.0, 14, 8) }
    pub const fn set_reg_rmt_clk_div_numerator(&mut self, value: u32) { set(&mut self.0, 14, 8, value) }
    pub const fn reg_rmt_clk_div_denominator(self) -> u32 { get(self.0, 22, 8) }
    pub const fn set_reg_rmt_clk_div_denominator(&mut self, value: u32) { set(&mut self.0, 22, 8, value) }
    pub const fn reg_adc_clk_src_sel(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_reg_adc_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl23(pub u32);

impl PeriClkCtrl23 {
    pub const fn reg_adc_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_adc_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_adc_clk_div_num(self) -> u32 { get(self.0, 1, 8) }
    pub const fn set_reg_adc_clk_div_num(&mut self, value: u32) { set(&mut self.0, 1, 8, value) }
    pub const fn reg_adc_clk_div_numerator(self) -> u32 { get(self.0, 9, 8) }
    pub const fn set_reg_adc_clk_div_numerator(&mut self, value: u32) { set(&mut self.0, 9, 8, value) }
    pub const fn reg_adc_clk_div_denominator(self) -> u32 { get(self.0, 17, 8) }
    pub const fn set_reg_adc_clk_div_denominator(&mut self, value: u32) { set(&mut self.0, 17, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl24(pub u32);

impl PeriClkCtrl24 {
    pub const fn reg_adc_sar1_clk_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_adc_sar1_clk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_adc_sar2_clk_div_num(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_reg_adc_sar2_clk_div_num(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn reg_pvt_clk_div_num(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_pvt_clk_div_num(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn reg_pvt_clk_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_reg_pvt_clk_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl25(pub u32);

impl PeriClkCtrl25 {
    pub const fn reg_pvt_peri_group_clk_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_pvt_peri_group_clk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_pvt_peri_group1_clk_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_pvt_peri_group1_clk_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_pvt_peri_group2_clk_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_pvt_peri_group2_clk_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_pvt_peri_group3_clk_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_pvt_peri_group3_clk_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_pvt_peri_group4_clk_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_pvt_peri_group4_clk_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_crypto_clk_src_sel(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_crypto_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn reg_crypto_aes_clk_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_reg_crypto_aes_clk_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn reg_crypto_ds_clk_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_reg_crypto_ds_clk_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn reg_crypto_ecc_clk_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_reg_crypto_ecc_clk_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn reg_crypto_hmac_clk_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_reg_crypto_hmac_clk_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn reg_crypto_rsa_clk_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_reg_crypto_rsa_clk_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn reg_crypto_sec_clk_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_reg_crypto_sec_clk_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn reg_crypto_sha_clk_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_reg_crypto_sha_clk_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn reg_crypto_ecdsa_clk_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_reg_crypto_ecdsa_clk_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn reg_crypto_km_clk_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_reg_crypto_km_clk_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn reg_isp_clk_src_sel(self) -> u32 { get(self.0, 23, 2) }
    pub const fn set_reg_isp_clk_src_sel(&mut self, value: u32) { set(&mut self.0, 23, 2, value) }
    pub const fn reg_isp_clk_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_reg_isp_clk_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl26(pub u32);

impl PeriClkCtrl26 {
    pub const fn reg_isp_clk_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_isp_clk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_iomux_clk_src_sel(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_iomux_clk_src_sel(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_iomux_clk_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_iomux_clk_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_iomux_clk_div_num(self) -> u32 { get(self.0, 10, 8) }
    pub const fn set_reg_iomux_clk_div_num(&mut self, value: u32) { set(&mut self.0, 10, 8, value) }
    pub const fn reg_h264_clk_src_sel(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_reg_h264_clk_src_sel(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn reg_h264_clk_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_reg_h264_clk_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn reg_h264_clk_div_num(self) -> u32 { get(self.0, 20, 8) }
    pub const fn set_reg_h264_clk_div_num(&mut self, value: u32) { set(&mut self.0, 20, 8, value) }
    pub const fn reg_padbist_rx_clk_src_sel(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_reg_padbist_rx_clk_src_sel(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn reg_padbist_rx_clk_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_reg_padbist_rx_clk_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriClkCtrl27(pub u32);

impl PeriClkCtrl27 {
    pub const fn reg_padbist_rx_clk_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_padbist_rx_clk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_padbist_tx_clk_src_sel(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_padbist_tx_clk_src_sel(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_padbist_tx_clk_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_padbist_tx_clk_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_padbist_tx_clk_div_num(self) -> u32 { get(self.0, 10, 8) }
    pub const fn set_reg_padbist_tx_clk_div_num(&mut self, value: u32) { set(&mut self.0, 10, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkForceOnCtrl0(pub u32);

impl ClkForceOnCtrl0 {
    pub const fn reg_cpuicm_gated_clk_force_on(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_cpuicm_gated_clk_force_on(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_tcm_cpu_clk_force_on(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_tcm_cpu_clk_force_on(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_busmon_cpu_clk_force_on(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_busmon_cpu_clk_force_on(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_l1cache_cpu_clk_force_on(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_l1cache_cpu_clk_force_on(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_l1cache_d_cpu_clk_force_on(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_l1cache_d_cpu_clk_force_on(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_l1cache_i0_cpu_clk_force_on(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_reg_l1cache_i0_cpu_clk_force_on(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn reg_l1cache_i1_cpu_clk_force_on(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_reg_l1cache_i1_cpu_clk_force_on(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn reg_trace_cpu_clk_force_on(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_reg_trace_cpu_clk_force_on(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn reg_trace_sys_clk_force_on(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_trace_sys_clk_force_on(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_l1cache_mem_clk_force_on(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_l1cache_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_l1cache_d_mem_clk_force_on(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_l1cache_d_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_l1cache_i0_mem_clk_force_on(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_l1cache_i0_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_l1cache_i1_mem_clk_force_on(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_reg_l1cache_i1_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn reg_l2cache_mem_clk_force_on(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_reg_l2cache_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn reg_l2mem_mem_clk_force_on(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_reg_l2mem_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn reg_sar1_clk_force_on(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_reg_sar1_clk_force_on(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn reg_sar2_clk_force_on(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_reg_sar2_clk_force_on(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn reg_gmac_tx_clk_force_on(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_reg_gmac_tx_clk_force_on(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpaCtrl0(pub u32);

impl DpaCtrl0 {
    pub const fn reg_sec_dpa_level(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_reg_sec_dpa_level(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn reg_sec_dpa_cfg_sel(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_sec_dpa_cfg_sel(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AnaPllCtrl0(pub u32);

impl AnaPllCtrl0 {
    pub const fn reg_plla_cal_end(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn reg_plla_cal_stop(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_plla_cal_stop(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_cpu_pll_cal_end(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn reg_cpu_pll_cal_stop(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_cpu_pll_cal_stop(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_sdio_pll_cal_end(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn reg_sdio_pll_cal_stop(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_reg_sdio_pll_cal_stop(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn reg_sys_pll_cal_end(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn reg_sys_pll_cal_stop(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_reg_sys_pll_cal_stop(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn reg_mspi_cal_end(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn reg_mspi_cal_stop(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_mspi_cal_stop(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpRstEn0(pub u32);

impl HpRstEn0 {
    pub const fn reg_rst_en_corectrl(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_rst_en_corectrl(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_rst_en_pvt_top(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_rst_en_pvt_top(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_rst_en_pvt_peri_group1(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_rst_en_pvt_peri_group1(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_rst_en_pvt_peri_group2(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_rst_en_pvt_peri_group2(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_rst_en_pvt_peri_group3(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_rst_en_pvt_peri_group3(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_rst_en_pvt_peri_group4(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_reg_rst_en_pvt_peri_group4(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn reg_rst_en_regdma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_reg_rst_en_regdma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn reg_rst_en_core0_global(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_reg_rst_en_core0_global(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn reg_rst_en_core1_global(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_rst_en_core1_global(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_rst_en_coretrace0(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_rst_en_coretrace0(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_rst_en_coretrace1(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_rst_en_coretrace1(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_rst_en_hp_tcm(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_rst_en_hp_tcm(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_rst_en_hp_cache(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_reg_rst_en_hp_cache(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn reg_rst_en_l1_i0_cache(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_reg_rst_en_l1_i0_cache(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn reg_rst_en_l1_i1_cache(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_reg_rst_en_l1_i1_cache(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn reg_rst_en_l1_d_cache(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_reg_rst_en_l1_d_cache(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn reg_rst_en_l2_cache(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_reg_rst_en_l2_cache(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn reg_rst_en_l2_mem(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_reg_rst_en_l2_mem(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn reg_rst_en_l2memmon(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_reg_rst_en_l2memmon(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn reg_rst_en_tcmmon(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_reg_rst_en_tcmmon(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn reg_rst_en_pvt_apb(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_reg_rst_en_pvt_apb(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn reg_rst_en_gdma(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_reg_rst_en_gdma(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn reg_rst_en_mspi_axi(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_reg_rst_en_mspi_axi(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn reg_rst_en_dual_mspi_axi(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_reg_rst_en_dual_mspi_axi(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn reg_rst_en_mspi_apb(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_reg_rst_en_mspi_apb(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn reg_rst_en_dual_mspi_apb(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_reg_rst_en_dual_mspi_apb(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn reg_rst_en_dsi_brg(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_reg_rst_en_dsi_brg(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn reg_rst_en_csi_host(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_reg_rst_en_csi_host(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn reg_rst_en_csi_brg(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_reg_rst_en_csi_brg(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn reg_rst_en_isp(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_reg_rst_en_isp(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn reg_rst_en_jpeg(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_reg_rst_en_jpeg(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn reg_rst_en_dma2d(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_reg_rst_en_dma2d(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpRstEn1(pub u32);

impl HpRstEn1 {
    pub const fn reg_rst_en_ppa(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_rst_en_ppa(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_rst_en_ahb_pdma(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_rst_en_ahb_pdma(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_rst_en_axi_pdma(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_rst_en_axi_pdma(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_rst_en_iomux(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_rst_en_iomux(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_rst_en_padbist(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_rst_en_padbist(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_rst_en_stimer(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_reg_rst_en_stimer(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn reg_rst_en_timergrp0(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_reg_rst_en_timergrp0(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn reg_rst_en_timergrp1(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_reg_rst_en_timergrp1(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn reg_rst_en_uart0_core(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_rst_en_uart0_core(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_rst_en_uart1_core(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_rst_en_uart1_core(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_rst_en_uart2_core(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_rst_en_uart2_core(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_rst_en_uart3_core(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_rst_en_uart3_core(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_rst_en_uart4_core(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_reg_rst_en_uart4_core(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn reg_rst_en_uart0_apb(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_reg_rst_en_uart0_apb(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn reg_rst_en_uart1_apb(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_reg_rst_en_uart1_apb(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn reg_rst_en_uart2_apb(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_reg_rst_en_uart2_apb(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn reg_rst_en_uart3_apb(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_reg_rst_en_uart3_apb(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn reg_rst_en_uart4_apb(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_reg_rst_en_uart4_apb(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn reg_rst_en_uhci(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_reg_rst_en_uhci(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn reg_rst_en_i3cmst(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_reg_rst_en_i3cmst(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn reg_rst_en_i3cslv(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_reg_rst_en_i3cslv(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn reg_rst_en_i2c1(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_reg_rst_en_i2c1(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn reg_rst_en_i2c0(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_reg_rst_en_i2c0(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn reg_rst_en_rmt(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_reg_rst_en_rmt(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn reg_rst_en_pwm0(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_reg_rst_en_pwm0(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn reg_rst_en_pwm1(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_reg_rst_en_pwm1(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn reg_rst_en_twai0(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_reg_rst_en_twai0(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn reg_rst_en_twai1(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_reg_rst_en_twai1(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn reg_rst_en_twai2(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_reg_rst_en_twai2(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn reg_rst_en_ledc(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_reg_rst_en_ledc(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn reg_rst_en_pcnt(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_reg_rst_en_pcnt(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn reg_rst_en_etm(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_reg_rst_en_etm(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpRstEn2(pub u32);

impl HpRstEn2 {
    pub const fn reg_rst_en_intrmtx(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_rst_en_intrmtx(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_rst_en_parlio(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_rst_en_parlio(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_rst_en_parlio_rx(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_rst_en_parlio_rx(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_rst_en_parlio_tx(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_rst_en_parlio_tx(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_rst_en_i2s0_apb(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_rst_en_i2s0_apb(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_rst_en_i2s1_apb(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_reg_rst_en_i2s1_apb(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn reg_rst_en_i2s2_apb(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_reg_rst_en_i2s2_apb(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn reg_rst_en_spi2(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_reg_rst_en_spi2(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn reg_rst_en_spi3(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_rst_en_spi3(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_rst_en_lcdcam(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_rst_en_lcdcam(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_rst_en_adc(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_rst_en_adc(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_rst_en_bitscrambler(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_rst_en_bitscrambler(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_rst_en_bitscrambler_rx(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_reg_rst_en_bitscrambler_rx(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn reg_rst_en_bitscrambler_tx(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_reg_rst_en_bitscrambler_tx(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn reg_rst_en_crypto(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_reg_rst_en_crypto(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn reg_rst_en_sec(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_reg_rst_en_sec(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn reg_rst_en_aes(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_reg_rst_en_aes(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn reg_rst_en_ds(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_reg_rst_en_ds(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn reg_rst_en_sha(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_reg_rst_en_sha(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn reg_rst_en_hmac(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_reg_rst_en_hmac(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn reg_rst_en_ecdsa(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_reg_rst_en_ecdsa(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn reg_rst_en_rsa(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_reg_rst_en_rsa(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn reg_rst_en_ecc(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_reg_rst_en_ecc(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn reg_rst_en_km(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_reg_rst_en_km(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn reg_rst_en_h264(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_reg_rst_en_h264(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpForceNorst0(pub u32);

impl HpForceNorst0 {
    pub const fn reg_force_norst_core0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_force_norst_core0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_force_norst_core1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_force_norst_core1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_force_norst_coretrace0(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_force_norst_coretrace0(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_force_norst_coretrace1(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_force_norst_coretrace1(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_force_norst_l2memmon(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_force_norst_l2memmon(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_force_norst_tcmmon(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_reg_force_norst_tcmmon(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn reg_force_norst_gdma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_reg_force_norst_gdma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn reg_force_norst_mspi_axi(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_reg_force_norst_mspi_axi(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn reg_force_norst_dual_mspi_axi(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_force_norst_dual_mspi_axi(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_force_norst_mspi_apb(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_force_norst_mspi_apb(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_force_norst_dual_mspi_apb(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_force_norst_dual_mspi_apb(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_force_norst_dsi_brg(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_force_norst_dsi_brg(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_force_norst_csi_host(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_reg_force_norst_csi_host(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn reg_force_norst_csi_brg(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_reg_force_norst_csi_brg(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn reg_force_norst_isp(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_reg_force_norst_isp(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn reg_force_norst_jpeg(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_reg_force_norst_jpeg(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn reg_force_norst_dma2d(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_reg_force_norst_dma2d(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn reg_force_norst_ppa(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_reg_force_norst_ppa(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn reg_force_norst_ahb_pdma(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_reg_force_norst_ahb_pdma(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn reg_force_norst_axi_pdma(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_reg_force_norst_axi_pdma(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn reg_force_norst_iomux(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_reg_force_norst_iomux(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn reg_force_norst_padbist(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_reg_force_norst_padbist(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn reg_force_norst_stimer(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_reg_force_norst_stimer(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn reg_force_norst_timergrp0(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_reg_force_norst_timergrp0(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn reg_force_norst_timergrp1(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_reg_force_norst_timergrp1(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn reg_force_norst_uart0(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_reg_force_norst_uart0(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn reg_force_norst_uart1(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_reg_force_norst_uart1(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn reg_force_norst_uart2(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_reg_force_norst_uart2(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn reg_force_norst_uart3(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_reg_force_norst_uart3(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn reg_force_norst_uart4(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_reg_force_norst_uart4(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn reg_force_norst_uhci(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_reg_force_norst_uhci(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn reg_force_norst_i3cmst(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_reg_force_norst_i3cmst(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpForceNorst1(pub u32);

impl HpForceNorst1 {
    pub const fn reg_force_norst_i3cslv(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_force_norst_i3cslv(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_force_norst_i2c1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_force_norst_i2c1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_force_norst_i2c0(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_force_norst_i2c0(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_force_norst_rmt(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_force_norst_rmt(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_force_norst_pwm0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_force_norst_pwm0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_force_norst_pwm1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_reg_force_norst_pwm1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn reg_force_norst_twai0(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_reg_force_norst_twai0(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn reg_force_norst_twai1(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_reg_force_norst_twai1(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn reg_force_norst_twai2(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_force_norst_twai2(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_force_norst_ledc(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_force_norst_ledc(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_force_norst_pcnt(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_force_norst_pcnt(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_force_norst_etm(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_force_norst_etm(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_force_norst_intrmtx(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_reg_force_norst_intrmtx(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn reg_force_norst_parlio(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_reg_force_norst_parlio(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn reg_force_norst_parlio_rx(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_reg_force_norst_parlio_rx(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn reg_force_norst_parlio_tx(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_reg_force_norst_parlio_tx(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn reg_force_norst_i2s0(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_reg_force_norst_i2s0(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn reg_force_norst_i2s1(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_reg_force_norst_i2s1(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn reg_force_norst_i2s2(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_reg_force_norst_i2s2(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn reg_force_norst_spi2(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_reg_force_norst_spi2(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn reg_force_norst_spi3(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_reg_force_norst_spi3(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn reg_force_norst_lcdcam(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_reg_force_norst_lcdcam(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn reg_force_norst_adc(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_reg_force_norst_adc(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn reg_force_norst_bitscrambler(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_reg_force_norst_bitscrambler(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn reg_force_norst_bitscrambler_rx(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_reg_force_norst_bitscrambler_rx(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn reg_force_norst_bitscrambler_tx(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_reg_force_norst_bitscrambler_tx(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn reg_force_norst_h264(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_reg_force_norst_h264(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpwdtCoreRstCtrl0(pub u32);

impl HpwdtCoreRstCtrl0 {
    pub const fn reg_hpcore_stall_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_hpcore_stall_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_hpcore_stall_wait_num(self) -> u32 { get(self.0, 1, 8) }
    pub const fn set_reg_hpcore_stall_wait_num(&mut self, value: u32) { set(&mut self.0, 1, 8, value) }
    pub const fn reg_wdt_hpcore_rst_len(self) -> u32 { get(self.0, 9, 8) }
    pub const fn set_reg_wdt_hpcore_rst_len(&mut self, value: u32) { set(&mut self.0, 9, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CpuSrcFreq0(pub u32);

impl CpuSrcFreq0 {
    pub const fn reg_cpu_src_freq(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CpuClkStatus0(pub u32);

impl CpuClkStatus0 {
    pub const fn reg_asic_or_fpga(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn reg_cpu_div_effect(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn reg_cpu_src_is_cpll(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn reg_cpu_div_num_cur(self) -> u32 { get(self.0, 3, 8) }
    pub const fn reg_cpu_div_numerator_cur(self) -> u32 { get(self.0, 11, 8) }
    pub const fn reg_cpu_div_denominator_cur(self) -> u32 { get(self.0, 19, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DbgClkCtrl0(pub u32);

impl DbgClkCtrl0 {
    pub const fn reg_dbg_ch0_sel(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_dbg_ch0_sel(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_dbg_ch1_sel(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_reg_dbg_ch1_sel(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn reg_dbg_ch0_div_num(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_reg_dbg_ch0_div_num(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DbgClkCtrl1(pub u32);

impl DbgClkCtrl1 {
    pub const fn reg_dbg_ch1_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_dbg_ch1_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_dbg_ch0_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_reg_dbg_ch0_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn reg_dbg_ch1_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_reg_dbg_ch1_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpcoreWdtResetSource0(pub u32);

impl HpcoreWdtResetSource0 {
    pub const fn reg_hpcore0_wdt_reset_source_sel(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_hpcore0_wdt_reset_source_sel(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_hpcore1_wdt_reset_source_sel(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_hpcore1_wdt_reset_source_sel(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

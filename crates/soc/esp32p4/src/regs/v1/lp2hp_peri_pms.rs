/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/lp2hp_peri_pms_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Lp2hpPeriPms {
    address: usize,
}

impl Lp2hpPeriPms {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn lp2hp_peri_pms_date(self) -> Reg<Lp2hpPeriPmsDate, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn lp2hp_peri_pms_clk_en(self) -> Reg<Lp2hpPeriPmsClkEn, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn lp_mm_pms_reg0(self) -> Reg<LpMmPmsReg0, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn lp_mm_pms_reg1(self) -> Reg<LpMmPmsReg1, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn lp_mm_pms_reg2(self) -> Reg<LpMmPmsReg2, RW> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn lp_mm_pms_reg3(self) -> Reg<LpMmPmsReg3, RW> { unsafe { Reg::new(self.address + 0x11c) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Lp2hpPeriPmsDate(pub u32);

impl Lp2hpPeriPmsDate {
    pub const fn lp2hp_peri_pms_date(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_lp2hp_peri_pms_date(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Lp2hpPeriPmsClkEn(pub u32);

impl Lp2hpPeriPmsClkEn {
    pub const fn lp2hp_peri_pms_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lp2hp_peri_pms_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpMmPmsReg0(pub u32);

impl LpMmPmsReg0 {
    pub const fn lp_mm_psram_allow(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lp_mm_psram_allow(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn lp_mm_flash_allow(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_lp_mm_flash_allow(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn lp_mm_l2mem_allow(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_lp_mm_l2mem_allow(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn lp_mm_l2rom_allow(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_lp_mm_l2rom_allow(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn lp_mm_trace0_allow(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_lp_mm_trace0_allow(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn lp_mm_trace1_allow(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_lp_mm_trace1_allow(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn lp_mm_cpu_bus_mon_allow(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_lp_mm_cpu_bus_mon_allow(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn lp_mm_l2mem_mon_allow(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_lp_mm_l2mem_mon_allow(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn lp_mm_spm_mon_allow(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_lp_mm_spm_mon_allow(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn lp_mm_cache_allow(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_lp_mm_cache_allow(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpMmPmsReg1(pub u32);

impl LpMmPmsReg1 {
    pub const fn lp_mm_hp_usbotg_allow(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lp_mm_hp_usbotg_allow(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn lp_mm_hp_usbotg11_allow(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_lp_mm_hp_usbotg11_allow(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn lp_mm_hp_usbotg11_wrap_allow(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_lp_mm_hp_usbotg11_wrap_allow(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn lp_mm_hp_gdma_allow(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_lp_mm_hp_gdma_allow(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn lp_mm_hp_sdmmc_allow(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_lp_mm_hp_sdmmc_allow(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn lp_mm_hp_ahb_pdma_allow(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_lp_mm_hp_ahb_pdma_allow(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn lp_mm_hp_jpeg_allow(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_lp_mm_hp_jpeg_allow(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn lp_mm_hp_ppa_allow(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_lp_mm_hp_ppa_allow(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn lp_mm_hp_dma2d_allow(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_lp_mm_hp_dma2d_allow(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn lp_mm_hp_key_manager_allow(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_lp_mm_hp_key_manager_allow(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn lp_mm_hp_axi_pdma_allow(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_lp_mm_hp_axi_pdma_allow(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn lp_mm_hp_flash_allow(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_lp_mm_hp_flash_allow(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn lp_mm_hp_psram_allow(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_lp_mm_hp_psram_allow(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn lp_mm_hp_crypto_allow(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_lp_mm_hp_crypto_allow(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn lp_mm_hp_gmac_allow(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_lp_mm_hp_gmac_allow(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn lp_mm_hp_usb_phy_allow(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_lp_mm_hp_usb_phy_allow(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn lp_mm_hp_pvt_allow(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_lp_mm_hp_pvt_allow(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn lp_mm_hp_csi_host_allow(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_lp_mm_hp_csi_host_allow(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn lp_mm_hp_dsi_host_allow(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_lp_mm_hp_dsi_host_allow(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn lp_mm_hp_isp_allow(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_lp_mm_hp_isp_allow(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn lp_mm_hp_h264_core_allow(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_lp_mm_hp_h264_core_allow(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn lp_mm_hp_rmt_allow(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_lp_mm_hp_rmt_allow(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn lp_mm_hp_bitscrambler_allow(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_lp_mm_hp_bitscrambler_allow(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn lp_mm_hp_axi_icm_allow(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_lp_mm_hp_axi_icm_allow(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn lp_mm_hp_peri_pms_allow(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_lp_mm_hp_peri_pms_allow(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn lp_mm_lp2hp_peri_pms_allow(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_lp_mm_lp2hp_peri_pms_allow(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn lp_mm_dma_pms_allow(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_lp_mm_dma_pms_allow(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn lp_mm_hp_h264_dma2d_allow(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_lp_mm_hp_h264_dma2d_allow(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpMmPmsReg2(pub u32);

impl LpMmPmsReg2 {
    pub const fn lp_mm_hp_mcpwm0_allow(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lp_mm_hp_mcpwm0_allow(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn lp_mm_hp_mcpwm1_allow(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_lp_mm_hp_mcpwm1_allow(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn lp_mm_hp_timer_group0_allow(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_lp_mm_hp_timer_group0_allow(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn lp_mm_hp_timer_group1_allow(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_lp_mm_hp_timer_group1_allow(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn lp_mm_hp_i2c0_allow(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_lp_mm_hp_i2c0_allow(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn lp_mm_hp_i2c1_allow(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_lp_mm_hp_i2c1_allow(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn lp_mm_hp_i2s0_allow(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_lp_mm_hp_i2s0_allow(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn lp_mm_hp_i2s1_allow(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_lp_mm_hp_i2s1_allow(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn lp_mm_hp_i2s2_allow(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_lp_mm_hp_i2s2_allow(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn lp_mm_hp_pcnt_allow(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_lp_mm_hp_pcnt_allow(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn lp_mm_hp_uart0_allow(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_lp_mm_hp_uart0_allow(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn lp_mm_hp_uart1_allow(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_lp_mm_hp_uart1_allow(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn lp_mm_hp_uart2_allow(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_lp_mm_hp_uart2_allow(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn lp_mm_hp_uart3_allow(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_lp_mm_hp_uart3_allow(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn lp_mm_hp_uart4_allow(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_lp_mm_hp_uart4_allow(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn lp_mm_hp_parlio_allow(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_lp_mm_hp_parlio_allow(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn lp_mm_hp_gpspi2_allow(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_lp_mm_hp_gpspi2_allow(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn lp_mm_hp_gpspi3_allow(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_lp_mm_hp_gpspi3_allow(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn lp_mm_hp_usbdevice_allow(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_lp_mm_hp_usbdevice_allow(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn lp_mm_hp_ledc_allow(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_lp_mm_hp_ledc_allow(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn lp_mm_hp_etm_allow(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_lp_mm_hp_etm_allow(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn lp_mm_hp_intrmtx_allow(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_lp_mm_hp_intrmtx_allow(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn lp_mm_hp_twai0_allow(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_lp_mm_hp_twai0_allow(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn lp_mm_hp_twai1_allow(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_lp_mm_hp_twai1_allow(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn lp_mm_hp_twai2_allow(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_lp_mm_hp_twai2_allow(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn lp_mm_hp_i3c_mst_allow(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_lp_mm_hp_i3c_mst_allow(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn lp_mm_hp_i3c_slv_allow(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_lp_mm_hp_i3c_slv_allow(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn lp_mm_hp_lcdcam_allow(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_lp_mm_hp_lcdcam_allow(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn lp_mm_hp_adc_allow(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_lp_mm_hp_adc_allow(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn lp_mm_hp_uhci_allow(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lp_mm_hp_uhci_allow(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpMmPmsReg3(pub u32);

impl LpMmPmsReg3 {
    pub const fn lp_mm_hp_gpio_allow(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lp_mm_hp_gpio_allow(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn lp_mm_hp_iomux_allow(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_lp_mm_hp_iomux_allow(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn lp_mm_hp_systimer_allow(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_lp_mm_hp_systimer_allow(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn lp_mm_hp_sys_reg_allow(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_lp_mm_hp_sys_reg_allow(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn lp_mm_hp_clkrst_allow(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_lp_mm_hp_clkrst_allow(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

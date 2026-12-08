/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/interrupt_core1_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct InterruptCore1 {
    address: usize,
}

impl InterruptCore1 {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn lp_rtc_int_map(self) -> Reg<LpRtcIntMap, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn lp_wdt_int_map(self) -> Reg<LpWdtIntMap, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn lp_timer_reg_int_map(self, n: usize) -> Reg<LpTimerRegIntMap, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x8 + n * 0x4) } }
    pub const fn mb_hp_int_map(self) -> Reg<MbHpIntMap, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn mb_lp_int_map(self) -> Reg<MbLpIntMap, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn pmu_reg_int_map(self, n: usize) -> Reg<PmuRegIntMap, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x18 + n * 0x4) } }
    pub const fn lp_anaperi_int_map(self) -> Reg<LpAnaperiIntMap, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn lp_adc_int_map(self) -> Reg<LpAdcIntMap, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn lp_gpio_int_map(self) -> Reg<LpGpioIntMap, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn lp_i2c_int_map(self) -> Reg<LpI2cIntMap, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn lp_i2s_int_map(self) -> Reg<LpI2sIntMap, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn lp_spi_int_map(self) -> Reg<LpSpiIntMap, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn lp_touch_int_map(self) -> Reg<LpTouchIntMap, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn lp_tsens_int_map(self) -> Reg<LpTsensIntMap, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn lp_uart_int_map(self) -> Reg<LpUartIntMap, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn lp_efuse_int_map(self) -> Reg<LpEfuseIntMap, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn lp_sw_int_map(self) -> Reg<LpSwIntMap, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn lp_sysreg_int_map(self) -> Reg<LpSysregIntMap, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn lp_huk_int_map(self) -> Reg<LpHukIntMap, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn sys_icm_int_map(self) -> Reg<SysIcmIntMap, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn usb_device_int_map(self) -> Reg<UsbDeviceIntMap, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn sdio_host_int_map(self) -> Reg<SdioHostIntMap, RW> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn gdma_int_map(self) -> Reg<GdmaIntMap, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn spi2_int_map(self) -> Reg<Spi2IntMap, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn spi3_int_map(self) -> Reg<Spi3IntMap, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn i2s_int_map(self, n: usize) -> Reg<I2sIntMap, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x6c + n * 0x4) } }
    pub const fn uhci0_int_map(self) -> Reg<Uhci0IntMap, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn uart_int_map(self, n: usize) -> Reg<UartIntMap, RW> { assert!(n < 5); unsafe { Reg::new(self.address + 0x7c + n * 0x4) } }
    pub const fn lcd_cam_int_map(self) -> Reg<LcdCamIntMap, RW> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn adc_int_map(self) -> Reg<AdcIntMap, RW> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn pwm_int_map(self, n: usize) -> Reg<PwmIntMap, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x98 + n * 0x4) } }
    pub const fn can_int_map(self, n: usize) -> Reg<CanIntMap, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0xa0 + n * 0x4) } }
    pub const fn rmt_int_map(self) -> Reg<RmtIntMap, RW> { unsafe { Reg::new(self.address + 0xac) } }
    pub const fn i2c_int_map(self, n: usize) -> Reg<I2cIntMap, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xb0 + n * 0x4) } }
    pub const fn timergrp0_t_int_map(self, n: usize) -> Reg<Timergrp0TIntMap, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xb8 + n * 0x4) } }
    pub const fn timergrp_wdt_int_map(self, n: usize) -> Reg<TimergrpWdtIntMap, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xc0 + n * 0xc) } }
    pub const fn timergrp1_t_int_map(self, n: usize) -> Reg<Timergrp1TIntMap, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xc4 + n * 0x4) } }
    pub const fn ledc_int_map(self) -> Reg<LedcIntMap, RW> { unsafe { Reg::new(self.address + 0xd0) } }
    pub const fn systimer_target_int_map(self, n: usize) -> Reg<SystimerTargetIntMap, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0xd4 + n * 0x4) } }
    pub const fn ahb_pdma_in_ch_int_map(self, n: usize) -> Reg<AhbPdmaInChIntMap, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0xe0 + n * 0x4) } }
    pub const fn ahb_pdma_out_ch_int_map(self, n: usize) -> Reg<AhbPdmaOutChIntMap, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0xec + n * 0x4) } }
    pub const fn axi_pdma_in_ch_int_map(self, n: usize) -> Reg<AxiPdmaInChIntMap, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0xf8 + n * 0x4) } }
    pub const fn axi_pdma_out_ch_int_map(self, n: usize) -> Reg<AxiPdmaOutChIntMap, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x104 + n * 0x4) } }
    pub const fn rsa_int_map(self) -> Reg<RsaIntMap, RW> { unsafe { Reg::new(self.address + 0x110) } }
    pub const fn aes_int_map(self) -> Reg<AesIntMap, RW> { unsafe { Reg::new(self.address + 0x114) } }
    pub const fn sha_int_map(self) -> Reg<ShaIntMap, RW> { unsafe { Reg::new(self.address + 0x118) } }
    pub const fn ecc_int_map(self) -> Reg<EccIntMap, RW> { unsafe { Reg::new(self.address + 0x11c) } }
    pub const fn ecdsa_int_map(self) -> Reg<EcdsaIntMap, RW> { unsafe { Reg::new(self.address + 0x120) } }
    pub const fn km_int_map(self) -> Reg<KmIntMap, RW> { unsafe { Reg::new(self.address + 0x124) } }
    pub const fn gpio_int_map(self, n: usize) -> Reg<GpioIntMap, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x128 + n * 0x4) } }
    pub const fn gpio_pad_comp_int_map(self) -> Reg<GpioPadCompIntMap, RW> { unsafe { Reg::new(self.address + 0x138) } }
    pub const fn cpu_int_from_cpu_map(self, n: usize) -> Reg<CpuIntFromCpuMap, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x13c + n * 0x4) } }
    pub const fn cache_int_map(self) -> Reg<CacheIntMap, RW> { unsafe { Reg::new(self.address + 0x14c) } }
    pub const fn flash_mspi_int_map(self) -> Reg<FlashMspiIntMap, RW> { unsafe { Reg::new(self.address + 0x150) } }
    pub const fn csi_bridge_int_map(self) -> Reg<CsiBridgeIntMap, RW> { unsafe { Reg::new(self.address + 0x154) } }
    pub const fn dsi_bridge_int_map(self) -> Reg<DsiBridgeIntMap, RW> { unsafe { Reg::new(self.address + 0x158) } }
    pub const fn csi_int_map(self) -> Reg<CsiIntMap, RW> { unsafe { Reg::new(self.address + 0x15c) } }
    pub const fn dsi_int_map(self) -> Reg<DsiIntMap, RW> { unsafe { Reg::new(self.address + 0x160) } }
    pub const fn gmii_phy_int_map(self) -> Reg<GmiiPhyIntMap, RW> { unsafe { Reg::new(self.address + 0x164) } }
    pub const fn lpi_int_map(self) -> Reg<LpiIntMap, RW> { unsafe { Reg::new(self.address + 0x168) } }
    pub const fn pmt_int_map(self) -> Reg<PmtIntMap, RW> { unsafe { Reg::new(self.address + 0x16c) } }
    pub const fn sbd_int_map(self) -> Reg<SbdIntMap, RW> { unsafe { Reg::new(self.address + 0x170) } }
    pub const fn usb_otg_int_map(self) -> Reg<UsbOtgIntMap, RW> { unsafe { Reg::new(self.address + 0x174) } }
    pub const fn usb_otg_endp_multi_proc_int_map(self) -> Reg<UsbOtgEndpMultiProcIntMap, RW> { unsafe { Reg::new(self.address + 0x178) } }
    pub const fn jpeg_int_map(self) -> Reg<JpegIntMap, RW> { unsafe { Reg::new(self.address + 0x17c) } }
    pub const fn ppa_int_map(self) -> Reg<PpaIntMap, RW> { unsafe { Reg::new(self.address + 0x180) } }
    pub const fn core0_trace_int_map(self) -> Reg<Core0TraceIntMap, RW> { unsafe { Reg::new(self.address + 0x184) } }
    pub const fn trace_int_map(self) -> Reg<TraceIntMap, RW> { unsafe { Reg::new(self.address + 0x188) } }
    pub const fn hp_core_ctrl_int_map(self) -> Reg<HpCoreCtrlIntMap, RW> { unsafe { Reg::new(self.address + 0x18c) } }
    pub const fn isp_int_map(self) -> Reg<IspIntMap, RW> { unsafe { Reg::new(self.address + 0x190) } }
    pub const fn i3c_mst_int_map(self) -> Reg<I3cMstIntMap, RW> { unsafe { Reg::new(self.address + 0x194) } }
    pub const fn i3c_slv_int_map(self) -> Reg<I3cSlvIntMap, RW> { unsafe { Reg::new(self.address + 0x198) } }
    pub const fn usb_otg11_int_map(self) -> Reg<UsbOtg11IntMap, RW> { unsafe { Reg::new(self.address + 0x19c) } }
    pub const fn dma2d_in_ch_int_map(self, n: usize) -> Reg<Dma2dInChIntMap, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x1a0 + n * 0x4) } }
    pub const fn dma2d_out_ch_int_map(self, n: usize) -> Reg<Dma2dOutChIntMap, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x1a8 + n * 0x4) } }
    pub const fn psram_mspi_int_map(self) -> Reg<PsramMspiIntMap, RW> { unsafe { Reg::new(self.address + 0x1b4) } }
    pub const fn hp_sysreg_int_map(self) -> Reg<HpSysregIntMap, RW> { unsafe { Reg::new(self.address + 0x1b8) } }
    pub const fn pcnt_int_map(self) -> Reg<PcntIntMap, RW> { unsafe { Reg::new(self.address + 0x1bc) } }
    pub const fn hp_pau_int_map(self) -> Reg<HpPauIntMap, RW> { unsafe { Reg::new(self.address + 0x1c0) } }
    pub const fn hp_parlio_rx_int_map(self) -> Reg<HpParlioRxIntMap, RW> { unsafe { Reg::new(self.address + 0x1c4) } }
    pub const fn hp_parlio_tx_int_map(self) -> Reg<HpParlioTxIntMap, RW> { unsafe { Reg::new(self.address + 0x1c8) } }
    pub const fn h264_dma2d_out_ch_int_map(self, n: usize) -> Reg<H264Dma2dOutChIntMap, RW> { assert!(n < 5); unsafe { Reg::new(self.address + 0x1cc + n * 0x4) } }
    pub const fn h264_dma2d_in_ch_int_map(self, n: usize) -> Reg<H264Dma2dInChIntMap, RW> { assert!(n < 6); unsafe { Reg::new(self.address + 0x1e0 + n * 0x4) } }
    pub const fn h264_reg_int_map(self) -> Reg<H264RegIntMap, RW> { unsafe { Reg::new(self.address + 0x1f8) } }
    pub const fn assist_debug_int_map(self) -> Reg<AssistDebugIntMap, RW> { unsafe { Reg::new(self.address + 0x1fc) } }
    pub const fn intr_status_reg(self, n: usize) -> Reg<IntrStatusReg, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x200 + n * 0x4) } }
    pub const fn clock_gate(self) -> Reg<ClockGate, RW> { unsafe { Reg::new(self.address + 0x210) } }
    pub const fn interrupt_reg_date(self) -> Reg<InterruptRegDate, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpRtcIntMap(pub u32);

impl LpRtcIntMap {
    pub const fn lp_rtc_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lp_rtc_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpWdtIntMap(pub u32);

impl LpWdtIntMap {
    pub const fn lp_wdt_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lp_wdt_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpTimerRegIntMap(pub u32);

impl LpTimerRegIntMap {
    pub const fn lp_timer_reg_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lp_timer_reg_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MbHpIntMap(pub u32);

impl MbHpIntMap {
    pub const fn mb_hp_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_mb_hp_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MbLpIntMap(pub u32);

impl MbLpIntMap {
    pub const fn mb_lp_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_mb_lp_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PmuRegIntMap(pub u32);

impl PmuRegIntMap {
    pub const fn pmu_reg_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_pmu_reg_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpAnaperiIntMap(pub u32);

impl LpAnaperiIntMap {
    pub const fn lp_anaperi_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lp_anaperi_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpAdcIntMap(pub u32);

impl LpAdcIntMap {
    pub const fn lp_adc_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lp_adc_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpGpioIntMap(pub u32);

impl LpGpioIntMap {
    pub const fn lp_gpio_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lp_gpio_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpI2cIntMap(pub u32);

impl LpI2cIntMap {
    pub const fn lp_i2c_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lp_i2c_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpI2sIntMap(pub u32);

impl LpI2sIntMap {
    pub const fn lp_i2s_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lp_i2s_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpSpiIntMap(pub u32);

impl LpSpiIntMap {
    pub const fn lp_spi_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lp_spi_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpTouchIntMap(pub u32);

impl LpTouchIntMap {
    pub const fn lp_touch_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lp_touch_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpTsensIntMap(pub u32);

impl LpTsensIntMap {
    pub const fn lp_tsens_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lp_tsens_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpUartIntMap(pub u32);

impl LpUartIntMap {
    pub const fn lp_uart_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lp_uart_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpEfuseIntMap(pub u32);

impl LpEfuseIntMap {
    pub const fn lp_efuse_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lp_efuse_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpSwIntMap(pub u32);

impl LpSwIntMap {
    pub const fn lp_sw_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lp_sw_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpSysregIntMap(pub u32);

impl LpSysregIntMap {
    pub const fn lp_sysreg_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lp_sysreg_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpHukIntMap(pub u32);

impl LpHukIntMap {
    pub const fn lp_huk_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lp_huk_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SysIcmIntMap(pub u32);

impl SysIcmIntMap {
    pub const fn sys_icm_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_sys_icm_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbDeviceIntMap(pub u32);

impl UsbDeviceIntMap {
    pub const fn usb_device_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_usb_device_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SdioHostIntMap(pub u32);

impl SdioHostIntMap {
    pub const fn sdio_host_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_sdio_host_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GdmaIntMap(pub u32);

impl GdmaIntMap {
    pub const fn gdma_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_gdma_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Spi2IntMap(pub u32);

impl Spi2IntMap {
    pub const fn spi2_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_spi2_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Spi3IntMap(pub u32);

impl Spi3IntMap {
    pub const fn spi3_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_spi3_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2sIntMap(pub u32);

impl I2sIntMap {
    pub const fn i2s_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_i2s_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Uhci0IntMap(pub u32);

impl Uhci0IntMap {
    pub const fn uhci0_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_uhci0_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UartIntMap(pub u32);

impl UartIntMap {
    pub const fn uart_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_uart_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LcdCamIntMap(pub u32);

impl LcdCamIntMap {
    pub const fn lcd_cam_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lcd_cam_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AdcIntMap(pub u32);

impl AdcIntMap {
    pub const fn adc_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_adc_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PwmIntMap(pub u32);

impl PwmIntMap {
    pub const fn pwm_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_pwm_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CanIntMap(pub u32);

impl CanIntMap {
    pub const fn can_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_can_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RmtIntMap(pub u32);

impl RmtIntMap {
    pub const fn rmt_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_rmt_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2cIntMap(pub u32);

impl I2cIntMap {
    pub const fn i2c_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_i2c_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Timergrp0TIntMap(pub u32);

impl Timergrp0TIntMap {
    pub const fn timergrp0_t_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_timergrp0_t_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimergrpWdtIntMap(pub u32);

impl TimergrpWdtIntMap {
    pub const fn timergrp_wdt_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_timergrp_wdt_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Timergrp1TIntMap(pub u32);

impl Timergrp1TIntMap {
    pub const fn timergrp1_t_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_timergrp1_t_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LedcIntMap(pub u32);

impl LedcIntMap {
    pub const fn ledc_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_ledc_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SystimerTargetIntMap(pub u32);

impl SystimerTargetIntMap {
    pub const fn systimer_target_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_systimer_target_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AhbPdmaInChIntMap(pub u32);

impl AhbPdmaInChIntMap {
    pub const fn ahb_pdma_in_ch_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_ahb_pdma_in_ch_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AhbPdmaOutChIntMap(pub u32);

impl AhbPdmaOutChIntMap {
    pub const fn ahb_pdma_out_ch_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_ahb_pdma_out_ch_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AxiPdmaInChIntMap(pub u32);

impl AxiPdmaInChIntMap {
    pub const fn axi_pdma_in_ch_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_axi_pdma_in_ch_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AxiPdmaOutChIntMap(pub u32);

impl AxiPdmaOutChIntMap {
    pub const fn axi_pdma_out_ch_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_axi_pdma_out_ch_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RsaIntMap(pub u32);

impl RsaIntMap {
    pub const fn rsa_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_rsa_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AesIntMap(pub u32);

impl AesIntMap {
    pub const fn aes_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_aes_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ShaIntMap(pub u32);

impl ShaIntMap {
    pub const fn sha_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_sha_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EccIntMap(pub u32);

impl EccIntMap {
    pub const fn ecc_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_ecc_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EcdsaIntMap(pub u32);

impl EcdsaIntMap {
    pub const fn ecdsa_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_ecdsa_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct KmIntMap(pub u32);

impl KmIntMap {
    pub const fn km_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_km_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioIntMap(pub u32);

impl GpioIntMap {
    pub const fn gpio_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_gpio_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioPadCompIntMap(pub u32);

impl GpioPadCompIntMap {
    pub const fn gpio_pad_comp_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_gpio_pad_comp_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CpuIntFromCpuMap(pub u32);

impl CpuIntFromCpuMap {
    pub const fn cpu_int_from_cpu_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_cpu_int_from_cpu_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CacheIntMap(pub u32);

impl CacheIntMap {
    pub const fn cache_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_cache_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FlashMspiIntMap(pub u32);

impl FlashMspiIntMap {
    pub const fn flash_mspi_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_flash_mspi_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CsiBridgeIntMap(pub u32);

impl CsiBridgeIntMap {
    pub const fn csi_bridge_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_csi_bridge_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DsiBridgeIntMap(pub u32);

impl DsiBridgeIntMap {
    pub const fn dsi_bridge_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_dsi_bridge_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CsiIntMap(pub u32);

impl CsiIntMap {
    pub const fn csi_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_csi_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DsiIntMap(pub u32);

impl DsiIntMap {
    pub const fn dsi_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_dsi_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GmiiPhyIntMap(pub u32);

impl GmiiPhyIntMap {
    pub const fn gmii_phy_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_gmii_phy_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpiIntMap(pub u32);

impl LpiIntMap {
    pub const fn lpi_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lpi_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PmtIntMap(pub u32);

impl PmtIntMap {
    pub const fn pmt_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_pmt_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SbdIntMap(pub u32);

impl SbdIntMap {
    pub const fn sbd_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_sbd_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbOtgIntMap(pub u32);

impl UsbOtgIntMap {
    pub const fn usb_otg_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_usb_otg_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbOtgEndpMultiProcIntMap(pub u32);

impl UsbOtgEndpMultiProcIntMap {
    pub const fn usb_otg_endp_multi_proc_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_usb_otg_endp_multi_proc_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct JpegIntMap(pub u32);

impl JpegIntMap {
    pub const fn jpeg_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_jpeg_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PpaIntMap(pub u32);

impl PpaIntMap {
    pub const fn ppa_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_ppa_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0TraceIntMap(pub u32);

impl Core0TraceIntMap {
    pub const fn core0_trace_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_core0_trace_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TraceIntMap(pub u32);

impl TraceIntMap {
    pub const fn core1_trace_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_core1_trace_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpCoreCtrlIntMap(pub u32);

impl HpCoreCtrlIntMap {
    pub const fn hp_core_ctrl_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_hp_core_ctrl_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IspIntMap(pub u32);

impl IspIntMap {
    pub const fn isp_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_isp_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I3cMstIntMap(pub u32);

impl I3cMstIntMap {
    pub const fn i3c_mst_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_i3c_mst_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I3cSlvIntMap(pub u32);

impl I3cSlvIntMap {
    pub const fn i3c_slv_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_i3c_slv_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbOtg11IntMap(pub u32);

impl UsbOtg11IntMap {
    pub const fn usb_otg11_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_usb_otg11_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dma2dInChIntMap(pub u32);

impl Dma2dInChIntMap {
    pub const fn dma2d_in_ch_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_dma2d_in_ch_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dma2dOutChIntMap(pub u32);

impl Dma2dOutChIntMap {
    pub const fn dma2d_out_ch_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_dma2d_out_ch_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramMspiIntMap(pub u32);

impl PsramMspiIntMap {
    pub const fn psram_mspi_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_psram_mspi_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSysregIntMap(pub u32);

impl HpSysregIntMap {
    pub const fn hp_sysreg_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_hp_sysreg_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PcntIntMap(pub u32);

impl PcntIntMap {
    pub const fn pcnt_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_pcnt_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpPauIntMap(pub u32);

impl HpPauIntMap {
    pub const fn hp_pau_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_hp_pau_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpParlioRxIntMap(pub u32);

impl HpParlioRxIntMap {
    pub const fn hp_parlio_rx_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_hp_parlio_rx_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpParlioTxIntMap(pub u32);

impl HpParlioTxIntMap {
    pub const fn hp_parlio_tx_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_hp_parlio_tx_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct H264Dma2dOutChIntMap(pub u32);

impl H264Dma2dOutChIntMap {
    pub const fn h264_dma2d_out_ch_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_h264_dma2d_out_ch_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct H264Dma2dInChIntMap(pub u32);

impl H264Dma2dInChIntMap {
    pub const fn h264_dma2d_in_ch_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_h264_dma2d_in_ch_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct H264RegIntMap(pub u32);

impl H264RegIntMap {
    pub const fn h264_reg_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_h264_reg_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AssistDebugIntMap(pub u32);

impl AssistDebugIntMap {
    pub const fn assist_debug_int_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_assist_debug_int_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntrStatusReg(pub u32);

impl IntrStatusReg {
    pub const fn intr_status(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClockGate(pub u32);

impl ClockGate {
    pub const fn reg_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InterruptRegDate(pub u32);

impl InterruptRegDate {
    pub const fn interrupt_reg_date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_interrupt_reg_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

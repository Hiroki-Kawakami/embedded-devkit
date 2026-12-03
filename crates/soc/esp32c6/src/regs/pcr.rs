/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/pcr_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Pcr {
    address: usize,
}

impl Pcr {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn uart_conf(self, n: usize) -> Reg<UartConf, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x0 + n * 0xc) } }
    pub const fn uart_sclk_conf(self, n: usize) -> Reg<UartSclkConf, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x4 + n * 0xc) } }
    pub const fn uart_pd_ctrl(self, n: usize) -> Reg<UartPdCtrl, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x8 + n * 0xc) } }
    pub const fn mspi_conf(self) -> Reg<MspiConf, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn mspi_clk_conf(self) -> Reg<MspiClkConf, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn i2c_conf(self) -> Reg<I2cConf, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn i2c_sclk_conf(self) -> Reg<I2cSclkConf, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn uhci_conf(self) -> Reg<UhciConf, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn rmt_conf(self) -> Reg<RmtConf, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn rmt_sclk_conf(self) -> Reg<RmtSclkConf, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn ledc_conf(self) -> Reg<LedcConf, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn ledc_sclk_conf(self) -> Reg<LedcSclkConf, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn timergroup_conf(self, n: usize) -> Reg<TimergroupConf, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x3c + n * 0xc) } }
    pub const fn timergroup_timer_clk_conf(self, n: usize) -> Reg<TimergroupTimerClkConf, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x40 + n * 0xc) } }
    pub const fn timergroup_wdt_clk_conf(self, n: usize) -> Reg<TimergroupWdtClkConf, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x44 + n * 0xc) } }
    pub const fn systimer_conf(self) -> Reg<SystimerConf, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn systimer_func_clk_conf(self) -> Reg<SystimerFuncClkConf, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn twai_conf(self, n: usize) -> Reg<TwaiConf, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x5c + n * 0x8) } }
    pub const fn twai_func_clk_conf(self, n: usize) -> Reg<TwaiFuncClkConf, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x60 + n * 0x8) } }
    pub const fn i2s_conf(self) -> Reg<I2sConf, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn i2s_tx_clkm_conf(self) -> Reg<I2sTxClkmConf, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn i2s_tx_clkm_div_conf(self) -> Reg<I2sTxClkmDivConf, RW> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn i2s_rx_clkm_conf(self) -> Reg<I2sRxClkmConf, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn i2s_rx_clkm_div_conf(self) -> Reg<I2sRxClkmDivConf, RW> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn saradc_conf(self) -> Reg<SaradcConf, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn saradc_clkm_conf(self) -> Reg<SaradcClkmConf, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn tsens_clk_conf(self) -> Reg<TsensClkConf, RW> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn usb_device_conf(self) -> Reg<UsbDeviceConf, RW> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn intmtx_conf(self) -> Reg<IntmtxConf, RW> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn pcnt_conf(self) -> Reg<PcntConf, RW> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn etm_conf(self) -> Reg<EtmConf, RW> { unsafe { Reg::new(self.address + 0x98) } }
    pub const fn pwm_conf(self) -> Reg<PwmConf, RW> { unsafe { Reg::new(self.address + 0x9c) } }
    pub const fn pwm_clk_conf(self) -> Reg<PwmClkConf, RW> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn parl_io_conf(self) -> Reg<ParlIoConf, RW> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn parl_clk_rx_conf(self) -> Reg<ParlClkRxConf, RW> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn parl_clk_tx_conf(self) -> Reg<ParlClkTxConf, RW> { unsafe { Reg::new(self.address + 0xac) } }
    pub const fn sdio_slave_conf(self) -> Reg<SdioSlaveConf, RW> { unsafe { Reg::new(self.address + 0xb0) } }
    pub const fn pvt_monitor_conf(self) -> Reg<PvtMonitorConf, RW> { unsafe { Reg::new(self.address + 0xb4) } }
    pub const fn pvt_monitor_func_clk_conf(self) -> Reg<PvtMonitorFuncClkConf, RW> { unsafe { Reg::new(self.address + 0xb8) } }
    pub const fn gdma_conf(self) -> Reg<GdmaConf, RW> { unsafe { Reg::new(self.address + 0xbc) } }
    pub const fn spi2_conf(self) -> Reg<Spi2Conf, RW> { unsafe { Reg::new(self.address + 0xc0) } }
    pub const fn spi2_clkm_conf(self) -> Reg<Spi2ClkmConf, RW> { unsafe { Reg::new(self.address + 0xc4) } }
    pub const fn aes_conf(self) -> Reg<AesConf, RW> { unsafe { Reg::new(self.address + 0xc8) } }
    pub const fn sha_conf(self) -> Reg<ShaConf, RW> { unsafe { Reg::new(self.address + 0xcc) } }
    pub const fn rsa_conf(self) -> Reg<RsaConf, RW> { unsafe { Reg::new(self.address + 0xd0) } }
    pub const fn rsa_pd_ctrl(self) -> Reg<RsaPdCtrl, RW> { unsafe { Reg::new(self.address + 0xd4) } }
    pub const fn ecc_conf(self) -> Reg<EccConf, RW> { unsafe { Reg::new(self.address + 0xd8) } }
    pub const fn ecc_pd_ctrl(self) -> Reg<EccPdCtrl, RW> { unsafe { Reg::new(self.address + 0xdc) } }
    pub const fn ds_conf(self) -> Reg<DsConf, RW> { unsafe { Reg::new(self.address + 0xe0) } }
    pub const fn hmac_conf(self) -> Reg<HmacConf, RW> { unsafe { Reg::new(self.address + 0xe4) } }
    pub const fn iomux_conf(self) -> Reg<IomuxConf, RW> { unsafe { Reg::new(self.address + 0xe8) } }
    pub const fn iomux_clk_conf(self) -> Reg<IomuxClkConf, RW> { unsafe { Reg::new(self.address + 0xec) } }
    pub const fn mem_monitor_conf(self) -> Reg<MemMonitorConf, RW> { unsafe { Reg::new(self.address + 0xf0) } }
    pub const fn regdma_conf(self) -> Reg<RegdmaConf, RW> { unsafe { Reg::new(self.address + 0xf4) } }
    pub const fn retention_conf(self) -> Reg<RetentionConf, RW> { unsafe { Reg::new(self.address + 0xf8) } }
    pub const fn trace_conf(self) -> Reg<TraceConf, RW> { unsafe { Reg::new(self.address + 0xfc) } }
    pub const fn assist_conf(self) -> Reg<AssistConf, RW> { unsafe { Reg::new(self.address + 0x100) } }
    pub const fn cache_conf(self) -> Reg<CacheConf, RW> { unsafe { Reg::new(self.address + 0x104) } }
    pub const fn modem_apb_conf(self) -> Reg<ModemApbConf, RW> { unsafe { Reg::new(self.address + 0x108) } }
    pub const fn timeout_conf(self) -> Reg<TimeoutConf, RW> { unsafe { Reg::new(self.address + 0x10c) } }
    pub const fn sysclk_conf(self) -> Reg<SysclkConf, RW> { unsafe { Reg::new(self.address + 0x110) } }
    pub const fn cpu_waiti_conf(self) -> Reg<CpuWaitiConf, RW> { unsafe { Reg::new(self.address + 0x114) } }
    pub const fn cpu_freq_conf(self) -> Reg<CpuFreqConf, RW> { unsafe { Reg::new(self.address + 0x118) } }
    pub const fn ahb_freq_conf(self) -> Reg<AhbFreqConf, RW> { unsafe { Reg::new(self.address + 0x11c) } }
    pub const fn apb_freq_conf(self) -> Reg<ApbFreqConf, RW> { unsafe { Reg::new(self.address + 0x120) } }
    pub const fn sysclk_freq_query_0(self) -> Reg<SysclkFreqQuery0, R> { unsafe { Reg::new(self.address + 0x124) } }
    pub const fn pll_div_clk_en(self) -> Reg<PllDivClkEn, RW> { unsafe { Reg::new(self.address + 0x128) } }
    pub const fn ctrl_clk_out_en(self) -> Reg<CtrlClkOutEn, RW> { unsafe { Reg::new(self.address + 0x12c) } }
    pub const fn ctrl_tick_conf(self) -> Reg<CtrlTickConf, RW> { unsafe { Reg::new(self.address + 0x130) } }
    pub const fn ctrl_32k_conf(self) -> Reg<Ctrl32kConf, RW> { unsafe { Reg::new(self.address + 0x134) } }
    pub const fn sram_power_conf(self) -> Reg<SramPowerConf, RW> { unsafe { Reg::new(self.address + 0x138) } }
    pub const fn reset_event_bypass(self) -> Reg<ResetEventBypass, RW> { unsafe { Reg::new(self.address + 0xff0) } }
    pub const fn fpga_debug(self) -> Reg<FpgaDebug, RW> { unsafe { Reg::new(self.address + 0xff4) } }
    pub const fn clock_gate(self) -> Reg<ClockGate, RW> { unsafe { Reg::new(self.address + 0xff8) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0xffc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UartConf(pub u32);

impl UartConf {
    pub const fn uart_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_uart_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn uart_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_uart_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UartSclkConf(pub u32);

impl UartSclkConf {
    pub const fn uart_sclk_div_a(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_uart_sclk_div_a(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn uart_sclk_div_b(self) -> u32 { get(self.0, 6, 6) }
    pub const fn set_uart_sclk_div_b(&mut self, value: u32) { set(&mut self.0, 6, 6, value) }
    pub const fn uart_sclk_div_num(self) -> u32 { get(self.0, 12, 8) }
    pub const fn set_uart_sclk_div_num(&mut self, value: u32) { set(&mut self.0, 12, 8, value) }
    pub const fn uart_sclk_sel(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_uart_sclk_sel(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn uart_sclk_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_uart_sclk_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UartPdCtrl(pub u32);

impl UartPdCtrl {
    pub const fn uart_mem_force_pu(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_uart_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn uart_mem_force_pd(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_uart_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MspiConf(pub u32);

impl MspiConf {
    pub const fn mspi_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mspi_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mspi_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mspi_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mspi_pll_clk_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mspi_pll_clk_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MspiClkConf(pub u32);

impl MspiClkConf {
    pub const fn mspi_fast_ls_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_mspi_fast_ls_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn mspi_fast_hs_div_num(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_mspi_fast_hs_div_num(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2cConf(pub u32);

impl I2cConf {
    pub const fn i2c_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_i2c_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn i2c_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_i2c_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2cSclkConf(pub u32);

impl I2cSclkConf {
    pub const fn i2c_sclk_div_a(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_i2c_sclk_div_a(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn i2c_sclk_div_b(self) -> u32 { get(self.0, 6, 6) }
    pub const fn set_i2c_sclk_div_b(&mut self, value: u32) { set(&mut self.0, 6, 6, value) }
    pub const fn i2c_sclk_div_num(self) -> u32 { get(self.0, 12, 8) }
    pub const fn set_i2c_sclk_div_num(&mut self, value: u32) { set(&mut self.0, 12, 8, value) }
    pub const fn i2c_sclk_sel(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_i2c_sclk_sel(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn i2c_sclk_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_i2c_sclk_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UhciConf(pub u32);

impl UhciConf {
    pub const fn uhci_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_uhci_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn uhci_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_uhci_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RmtConf(pub u32);

impl RmtConf {
    pub const fn rmt_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rmt_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rmt_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rmt_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RmtSclkConf(pub u32);

impl RmtSclkConf {
    pub const fn rmt_sclk_div_a(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_rmt_sclk_div_a(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn rmt_sclk_div_b(self) -> u32 { get(self.0, 6, 6) }
    pub const fn set_rmt_sclk_div_b(&mut self, value: u32) { set(&mut self.0, 6, 6, value) }
    pub const fn rmt_sclk_div_num(self) -> u32 { get(self.0, 12, 8) }
    pub const fn set_rmt_sclk_div_num(&mut self, value: u32) { set(&mut self.0, 12, 8, value) }
    pub const fn rmt_sclk_sel(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_rmt_sclk_sel(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn rmt_sclk_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_rmt_sclk_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LedcConf(pub u32);

impl LedcConf {
    pub const fn ledc_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ledc_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ledc_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ledc_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LedcSclkConf(pub u32);

impl LedcSclkConf {
    pub const fn ledc_sclk_sel(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_ledc_sclk_sel(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn ledc_sclk_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_ledc_sclk_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimergroupConf(pub u32);

impl TimergroupConf {
    pub const fn tg_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tg_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tg_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tg_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimergroupTimerClkConf(pub u32);

impl TimergroupTimerClkConf {
    pub const fn tg_timer_clk_sel(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_tg_timer_clk_sel(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn tg_timer_clk_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_tg_timer_clk_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimergroupWdtClkConf(pub u32);

impl TimergroupWdtClkConf {
    pub const fn tg_wdt_clk_sel(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_tg_wdt_clk_sel(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn tg_wdt_clk_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_tg_wdt_clk_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SystimerConf(pub u32);

impl SystimerConf {
    pub const fn systimer_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_systimer_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn systimer_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_systimer_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SystimerFuncClkConf(pub u32);

impl SystimerFuncClkConf {
    pub const fn systimer_func_clk_sel(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_systimer_func_clk_sel(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn systimer_func_clk_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_systimer_func_clk_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TwaiConf(pub u32);

impl TwaiConf {
    pub const fn twai_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_twai_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn twai_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_twai_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TwaiFuncClkConf(pub u32);

impl TwaiFuncClkConf {
    pub const fn twai_func_clk_sel(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_twai_func_clk_sel(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn twai_func_clk_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_twai_func_clk_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2sConf(pub u32);

impl I2sConf {
    pub const fn i2s_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_i2s_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn i2s_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_i2s_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2sTxClkmConf(pub u32);

impl I2sTxClkmConf {
    pub const fn i2s_tx_clkm_div_num(self) -> u32 { get(self.0, 12, 8) }
    pub const fn set_i2s_tx_clkm_div_num(&mut self, value: u32) { set(&mut self.0, 12, 8, value) }
    pub const fn i2s_tx_clkm_sel(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_i2s_tx_clkm_sel(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn i2s_tx_clkm_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_i2s_tx_clkm_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2sTxClkmDivConf(pub u32);

impl I2sTxClkmDivConf {
    pub const fn i2s_tx_clkm_div_z(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_i2s_tx_clkm_div_z(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn i2s_tx_clkm_div_y(self) -> u32 { get(self.0, 9, 9) }
    pub const fn set_i2s_tx_clkm_div_y(&mut self, value: u32) { set(&mut self.0, 9, 9, value) }
    pub const fn i2s_tx_clkm_div_x(self) -> u32 { get(self.0, 18, 9) }
    pub const fn set_i2s_tx_clkm_div_x(&mut self, value: u32) { set(&mut self.0, 18, 9, value) }
    pub const fn i2s_tx_clkm_div_yn1(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_i2s_tx_clkm_div_yn1(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2sRxClkmConf(pub u32);

impl I2sRxClkmConf {
    pub const fn i2s_rx_clkm_div_num(self) -> u32 { get(self.0, 12, 8) }
    pub const fn set_i2s_rx_clkm_div_num(&mut self, value: u32) { set(&mut self.0, 12, 8, value) }
    pub const fn i2s_rx_clkm_sel(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_i2s_rx_clkm_sel(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn i2s_rx_clkm_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_i2s_rx_clkm_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn i2s_mclk_sel(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_i2s_mclk_sel(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2sRxClkmDivConf(pub u32);

impl I2sRxClkmDivConf {
    pub const fn i2s_rx_clkm_div_z(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_i2s_rx_clkm_div_z(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn i2s_rx_clkm_div_y(self) -> u32 { get(self.0, 9, 9) }
    pub const fn set_i2s_rx_clkm_div_y(&mut self, value: u32) { set(&mut self.0, 9, 9, value) }
    pub const fn i2s_rx_clkm_div_x(self) -> u32 { get(self.0, 18, 9) }
    pub const fn set_i2s_rx_clkm_div_x(&mut self, value: u32) { set(&mut self.0, 18, 9, value) }
    pub const fn i2s_rx_clkm_div_yn1(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_i2s_rx_clkm_div_yn1(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcConf(pub u32);

impl SaradcConf {
    pub const fn saradc_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_saradc_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn saradc_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_saradc_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn saradc_reg_clk_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_saradc_reg_clk_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn saradc_reg_rst_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_saradc_reg_rst_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SaradcClkmConf(pub u32);

impl SaradcClkmConf {
    pub const fn saradc_clkm_div_a(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_saradc_clkm_div_a(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn saradc_clkm_div_b(self) -> u32 { get(self.0, 6, 6) }
    pub const fn set_saradc_clkm_div_b(&mut self, value: u32) { set(&mut self.0, 6, 6, value) }
    pub const fn saradc_clkm_div_num(self) -> u32 { get(self.0, 12, 8) }
    pub const fn set_saradc_clkm_div_num(&mut self, value: u32) { set(&mut self.0, 12, 8, value) }
    pub const fn saradc_clkm_sel(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_saradc_clkm_sel(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn saradc_clkm_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_saradc_clkm_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TsensClkConf(pub u32);

impl TsensClkConf {
    pub const fn tsens_clk_sel(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_tsens_clk_sel(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn tsens_clk_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_tsens_clk_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn tsens_rst_en(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_tsens_rst_en(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbDeviceConf(pub u32);

impl UsbDeviceConf {
    pub const fn usb_device_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_usb_device_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn usb_device_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_usb_device_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntmtxConf(pub u32);

impl IntmtxConf {
    pub const fn intmtx_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_intmtx_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn intmtx_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_intmtx_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PcntConf(pub u32);

impl PcntConf {
    pub const fn pcnt_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_pcnt_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn pcnt_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_pcnt_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EtmConf(pub u32);

impl EtmConf {
    pub const fn etm_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_etm_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn etm_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_etm_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PwmConf(pub u32);

impl PwmConf {
    pub const fn pwm_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_pwm_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn pwm_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_pwm_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PwmClkConf(pub u32);

impl PwmClkConf {
    pub const fn pwm_div_num(self) -> u32 { get(self.0, 12, 8) }
    pub const fn set_pwm_div_num(&mut self, value: u32) { set(&mut self.0, 12, 8, value) }
    pub const fn pwm_clkm_sel(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_pwm_clkm_sel(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn pwm_clkm_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_pwm_clkm_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ParlIoConf(pub u32);

impl ParlIoConf {
    pub const fn parl_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_parl_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn parl_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_parl_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ParlClkRxConf(pub u32);

impl ParlClkRxConf {
    pub const fn parl_clk_rx_div_num(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_parl_clk_rx_div_num(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn parl_clk_rx_sel(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_parl_clk_rx_sel(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn parl_clk_rx_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_parl_clk_rx_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn parl_rx_rst_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_parl_rx_rst_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ParlClkTxConf(pub u32);

impl ParlClkTxConf {
    pub const fn parl_clk_tx_div_num(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_parl_clk_tx_div_num(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn parl_clk_tx_sel(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_parl_clk_tx_sel(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn parl_clk_tx_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_parl_clk_tx_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn parl_tx_rst_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_parl_tx_rst_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SdioSlaveConf(pub u32);

impl SdioSlaveConf {
    pub const fn sdio_slave_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_sdio_slave_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn sdio_slave_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sdio_slave_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PvtMonitorConf(pub u32);

impl PvtMonitorConf {
    pub const fn pvt_monitor_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_pvt_monitor_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn pvt_monitor_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_pvt_monitor_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn pvt_monitor_site1_clk_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_pvt_monitor_site1_clk_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn pvt_monitor_site2_clk_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_pvt_monitor_site2_clk_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn pvt_monitor_site3_clk_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_pvt_monitor_site3_clk_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PvtMonitorFuncClkConf(pub u32);

impl PvtMonitorFuncClkConf {
    pub const fn pvt_monitor_func_clk_div_num(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_pvt_monitor_func_clk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn pvt_monitor_func_clk_sel(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_pvt_monitor_func_clk_sel(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn pvt_monitor_func_clk_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_pvt_monitor_func_clk_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GdmaConf(pub u32);

impl GdmaConf {
    pub const fn gdma_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gdma_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gdma_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gdma_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Spi2Conf(pub u32);

impl Spi2Conf {
    pub const fn spi2_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_spi2_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn spi2_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_spi2_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Spi2ClkmConf(pub u32);

impl Spi2ClkmConf {
    pub const fn spi2_clkm_sel(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_spi2_clkm_sel(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn spi2_clkm_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_spi2_clkm_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AesConf(pub u32);

impl AesConf {
    pub const fn aes_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_aes_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn aes_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_aes_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ShaConf(pub u32);

impl ShaConf {
    pub const fn sha_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_sha_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn sha_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sha_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RsaConf(pub u32);

impl RsaConf {
    pub const fn rsa_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rsa_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rsa_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rsa_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RsaPdCtrl(pub u32);

impl RsaPdCtrl {
    pub const fn rsa_mem_pd(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rsa_mem_pd(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rsa_mem_force_pu(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rsa_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rsa_mem_force_pd(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rsa_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EccConf(pub u32);

impl EccConf {
    pub const fn ecc_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ecc_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ecc_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ecc_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EccPdCtrl(pub u32);

impl EccPdCtrl {
    pub const fn ecc_mem_pd(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ecc_mem_pd(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ecc_mem_force_pu(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ecc_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ecc_mem_force_pd(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ecc_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DsConf(pub u32);

impl DsConf {
    pub const fn ds_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ds_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ds_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ds_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HmacConf(pub u32);

impl HmacConf {
    pub const fn hmac_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_hmac_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn hmac_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_hmac_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IomuxConf(pub u32);

impl IomuxConf {
    pub const fn iomux_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_iomux_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn iomux_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_iomux_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IomuxClkConf(pub u32);

impl IomuxClkConf {
    pub const fn iomux_func_clk_sel(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_iomux_func_clk_sel(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn iomux_func_clk_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_iomux_func_clk_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MemMonitorConf(pub u32);

impl MemMonitorConf {
    pub const fn mem_monitor_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mem_monitor_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mem_monitor_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mem_monitor_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegdmaConf(pub u32);

impl RegdmaConf {
    pub const fn regdma_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_regdma_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn regdma_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_regdma_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RetentionConf(pub u32);

impl RetentionConf {
    pub const fn retention_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_retention_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn retention_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_retention_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TraceConf(pub u32);

impl TraceConf {
    pub const fn trace_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_trace_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn trace_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_trace_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AssistConf(pub u32);

impl AssistConf {
    pub const fn assist_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_assist_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn assist_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_assist_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CacheConf(pub u32);

impl CacheConf {
    pub const fn cache_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cache_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn cache_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_cache_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ModemApbConf(pub u32);

impl ModemApbConf {
    pub const fn modem_apb_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_modem_apb_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn modem_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_modem_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimeoutConf(pub u32);

impl TimeoutConf {
    pub const fn cpu_timeout_rst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_cpu_timeout_rst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn hp_timeout_rst_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_hp_timeout_rst_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SysclkConf(pub u32);

impl SysclkConf {
    pub const fn ls_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn hs_div_num(self) -> u32 { get(self.0, 8, 8) }
    pub const fn soc_clk_sel(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_soc_clk_sel(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn clk_xtal_freq(self) -> u32 { get(self.0, 24, 7) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CpuWaitiConf(pub u32);

impl CpuWaitiConf {
    pub const fn cpuperiod_sel(self) -> u32 { get(self.0, 0, 2) }
    pub const fn pll_freq_sel(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn cpu_wait_mode_force_on(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_cpu_wait_mode_force_on(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn cpu_waiti_delay_num(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_cpu_waiti_delay_num(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CpuFreqConf(pub u32);

impl CpuFreqConf {
    pub const fn cpu_ls_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_cpu_ls_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn cpu_hs_div_num(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_cpu_hs_div_num(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn cpu_hs_120m_force(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_cpu_hs_120m_force(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AhbFreqConf(pub u32);

impl AhbFreqConf {
    pub const fn ahb_ls_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_ahb_ls_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn ahb_hs_div_num(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_ahb_hs_div_num(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ApbFreqConf(pub u32);

impl ApbFreqConf {
    pub const fn apb_decrease_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_apb_decrease_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn apb_div_num(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_apb_div_num(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SysclkFreqQuery0(pub u32);

impl SysclkFreqQuery0 {
    pub const fn fosc_freq(self) -> u32 { get(self.0, 0, 8) }
    pub const fn pll_freq(self) -> u32 { get(self.0, 8, 10) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PllDivClkEn(pub u32);

impl PllDivClkEn {
    pub const fn pll_240m_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_pll_240m_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn pll_160m_clk_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_pll_160m_clk_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn pll_120m_clk_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_pll_120m_clk_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn pll_80m_clk_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_pll_80m_clk_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn pll_48m_clk_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_pll_48m_clk_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn pll_40m_clk_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_pll_40m_clk_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn pll_20m_clk_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_pll_20m_clk_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CtrlClkOutEn(pub u32);

impl CtrlClkOutEn {
    pub const fn clk20_oen(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk20_oen(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn clk22_oen(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_clk22_oen(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn clk44_oen(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_clk44_oen(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn clk_bb_oen(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_clk_bb_oen(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn clk80_oen(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_clk80_oen(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn clk160_oen(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_clk160_oen(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn clk_320m_oen(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_clk_320m_oen(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn clk_adc_inf_oen(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_clk_adc_inf_oen(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn clk_dac_cpu_oen(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_clk_dac_cpu_oen(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn clk40x_bb_oen(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_clk40x_bb_oen(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn clk_xtal_oen(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_clk_xtal_oen(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CtrlTickConf(pub u32);

impl CtrlTickConf {
    pub const fn xtal_tick_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_xtal_tick_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn fosc_tick_num(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_fosc_tick_num(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn tick_enable(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_tick_enable(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn rst_tick_cnt(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_rst_tick_cnt(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctrl32kConf(pub u32);

impl Ctrl32kConf {
    pub const fn _32k_sel(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_32k_sel(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SramPowerConf(pub u32);

impl SramPowerConf {
    pub const fn sram_force_pu(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_sram_force_pu(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn sram_force_pd(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_sram_force_pd(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn sram_clkgate_force_on(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_sram_clkgate_force_on(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn rom_force_pu(self) -> u32 { get(self.0, 12, 3) }
    pub const fn set_rom_force_pu(&mut self, value: u32) { set(&mut self.0, 12, 3, value) }
    pub const fn rom_force_pd(self) -> u32 { get(self.0, 15, 3) }
    pub const fn set_rom_force_pd(&mut self, value: u32) { set(&mut self.0, 15, 3, value) }
    pub const fn rom_clkgate_force_on(self) -> u32 { get(self.0, 18, 3) }
    pub const fn set_rom_clkgate_force_on(&mut self, value: u32) { set(&mut self.0, 18, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ResetEventBypass(pub u32);

impl ResetEventBypass {
    pub const fn reset_event_bypass_apm(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reset_event_bypass_apm(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reset_event_bypass(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reset_event_bypass(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FpgaDebug(pub u32);

impl FpgaDebug {
    pub const fn fpga_debug(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_fpga_debug(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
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

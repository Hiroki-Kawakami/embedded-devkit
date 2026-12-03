/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/interrupt_matrix_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct InterruptMatrix {
    address: usize,
}

impl InterruptMatrix {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn wifi_mac_intr_map(self) -> Reg<WifiMacIntrMap, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn wifi_mac_nmi_map(self) -> Reg<WifiMacNmiMap, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn wifi_pwr_intr_map(self) -> Reg<WifiPwrIntrMap, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn wifi_bb_intr_map(self) -> Reg<WifiBbIntrMap, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn bt_mac_intr_map(self) -> Reg<BtMacIntrMap, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn bt_bb_intr_map(self) -> Reg<BtBbIntrMap, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn bt_bb_nmi_map(self) -> Reg<BtBbNmiMap, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn lp_timer_intr_map(self) -> Reg<LpTimerIntrMap, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn coex_intr_map(self) -> Reg<CoexIntrMap, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn ble_timer_intr_map(self) -> Reg<BleTimerIntrMap, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn ble_sec_intr_map(self) -> Reg<BleSecIntrMap, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn i2c_mst_intr_map(self) -> Reg<I2cMstIntrMap, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn zb_mac_intr_map(self) -> Reg<ZbMacIntrMap, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn pmu_intr_map(self) -> Reg<PmuIntrMap, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn efuse_intr_map(self) -> Reg<EfuseIntrMap, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn lp_rtc_timer_intr_map(self) -> Reg<LpRtcTimerIntrMap, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn lp_uart_intr_map(self) -> Reg<LpUartIntrMap, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn lp_i2c_intr_map(self) -> Reg<LpI2cIntrMap, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn lp_wdt_intr_map(self) -> Reg<LpWdtIntrMap, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn lp_peri_timeout_intr_map(self) -> Reg<LpPeriTimeoutIntrMap, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn lp_apm_m_intr_map(self, n: usize) -> Reg<LpApmMIntrMap, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x50 + n * 0x4) } }
    pub const fn cpu_intr_from_cpu_map(self, n: usize) -> Reg<CpuIntrFromCpuMap, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x58 + n * 0x4) } }
    pub const fn assist_debug_intr_map(self) -> Reg<AssistDebugIntrMap, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn trace_intr_map(self) -> Reg<TraceIntrMap, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn cache_intr_map(self) -> Reg<CacheIntrMap, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn cpu_peri_timeout_intr_map(self) -> Reg<CpuPeriTimeoutIntrMap, RW> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn gpio_interrupt_pro_map(self) -> Reg<GpioInterruptProMap, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn gpio_interrupt_pro_nmi_map(self) -> Reg<GpioInterruptProNmiMap, RW> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn pau_intr_map(self) -> Reg<PauIntrMap, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn hp_peri_timeout_intr_map(self) -> Reg<HpPeriTimeoutIntrMap, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn modem_peri_timeout_intr_map(self) -> Reg<ModemPeriTimeoutIntrMap, RW> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn hp_apm_m_intr_map(self, n: usize) -> Reg<HpApmMIntrMap, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x8c + n * 0x4) } }
    pub const fn lp_apm0_intr_map(self) -> Reg<LpApm0IntrMap, RW> { unsafe { Reg::new(self.address + 0x9c) } }
    pub const fn mspi_intr_map(self) -> Reg<MspiIntrMap, RW> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn i2s_intr_map(self) -> Reg<I2sIntrMap, RW> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn uhci0_intr_map(self) -> Reg<Uhci0IntrMap, RW> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn uart_intr_map(self, n: usize) -> Reg<UartIntrMap, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xac + n * 0x4) } }
    pub const fn ledc_intr_map(self) -> Reg<LedcIntrMap, RW> { unsafe { Reg::new(self.address + 0xb4) } }
    pub const fn can_intr_map(self, n: usize) -> Reg<CanIntrMap, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xb8 + n * 0x4) } }
    pub const fn usb_intr_map(self) -> Reg<UsbIntrMap, RW> { unsafe { Reg::new(self.address + 0xc0) } }
    pub const fn rmt_intr_map(self) -> Reg<RmtIntrMap, RW> { unsafe { Reg::new(self.address + 0xc4) } }
    pub const fn i2c_ext0_intr_map(self) -> Reg<I2cExt0IntrMap, RW> { unsafe { Reg::new(self.address + 0xc8) } }
    pub const fn tg0_t_intr_map(self, n: usize) -> Reg<Tg0TIntrMap, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xcc + n * 0x4) } }
    pub const fn tg_wdt_intr_map(self, n: usize) -> Reg<TgWdtIntrMap, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xd4 + n * 0xc) } }
    pub const fn tg1_t_intr_map(self, n: usize) -> Reg<Tg1TIntrMap, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xd8 + n * 0x4) } }
    pub const fn systimer_target_intr_map(self, n: usize) -> Reg<SystimerTargetIntrMap, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0xe4 + n * 0x4) } }
    pub const fn apb_adc_intr_map(self) -> Reg<ApbAdcIntrMap, RW> { unsafe { Reg::new(self.address + 0xf0) } }
    pub const fn pwm_intr_map(self) -> Reg<PwmIntrMap, RW> { unsafe { Reg::new(self.address + 0xf4) } }
    pub const fn pcnt_intr_map(self) -> Reg<PcntIntrMap, RW> { unsafe { Reg::new(self.address + 0xf8) } }
    pub const fn parl_io_intr_map(self) -> Reg<ParlIoIntrMap, RW> { unsafe { Reg::new(self.address + 0xfc) } }
    pub const fn slc_intr_map(self, n: usize) -> Reg<SlcIntrMap, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x100 + n * 0x4) } }
    pub const fn dma_in_ch_intr_map(self, n: usize) -> Reg<DmaInChIntrMap, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x108 + n * 0x4) } }
    pub const fn dma_out_ch_intr_map(self, n: usize) -> Reg<DmaOutChIntrMap, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x114 + n * 0x4) } }
    pub const fn gpspi2_intr_map(self) -> Reg<Gpspi2IntrMap, RW> { unsafe { Reg::new(self.address + 0x120) } }
    pub const fn aes_intr_map(self) -> Reg<AesIntrMap, RW> { unsafe { Reg::new(self.address + 0x124) } }
    pub const fn sha_intr_map(self) -> Reg<ShaIntrMap, RW> { unsafe { Reg::new(self.address + 0x128) } }
    pub const fn rsa_intr_map(self) -> Reg<RsaIntrMap, RW> { unsafe { Reg::new(self.address + 0x12c) } }
    pub const fn ecc_intr_map(self) -> Reg<EccIntrMap, RW> { unsafe { Reg::new(self.address + 0x130) } }
    pub const fn int_status_reg(self, n: usize) -> Reg<IntStatusReg, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x134 + n * 0x4) } }
    pub const fn clock_gate(self) -> Reg<ClockGate, RW> { unsafe { Reg::new(self.address + 0x140) } }
    pub const fn interrupt_reg_date(self) -> Reg<InterruptRegDate, RW> { unsafe { Reg::new(self.address + 0x7fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WifiMacIntrMap(pub u32);

impl WifiMacIntrMap {
    pub const fn wifi_mac_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_wifi_mac_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WifiMacNmiMap(pub u32);

impl WifiMacNmiMap {
    pub const fn wifi_mac_nmi_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_wifi_mac_nmi_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WifiPwrIntrMap(pub u32);

impl WifiPwrIntrMap {
    pub const fn wifi_pwr_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_wifi_pwr_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WifiBbIntrMap(pub u32);

impl WifiBbIntrMap {
    pub const fn wifi_bb_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_wifi_bb_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BtMacIntrMap(pub u32);

impl BtMacIntrMap {
    pub const fn bt_mac_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_bt_mac_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BtBbIntrMap(pub u32);

impl BtBbIntrMap {
    pub const fn bt_bb_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_bt_bb_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BtBbNmiMap(pub u32);

impl BtBbNmiMap {
    pub const fn bt_bb_nmi_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_bt_bb_nmi_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpTimerIntrMap(pub u32);

impl LpTimerIntrMap {
    pub const fn lp_timer_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_lp_timer_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoexIntrMap(pub u32);

impl CoexIntrMap {
    pub const fn coex_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_coex_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BleTimerIntrMap(pub u32);

impl BleTimerIntrMap {
    pub const fn ble_timer_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_ble_timer_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BleSecIntrMap(pub u32);

impl BleSecIntrMap {
    pub const fn ble_sec_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_ble_sec_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2cMstIntrMap(pub u32);

impl I2cMstIntrMap {
    pub const fn i2c_mst_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_i2c_mst_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ZbMacIntrMap(pub u32);

impl ZbMacIntrMap {
    pub const fn zb_mac_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_zb_mac_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PmuIntrMap(pub u32);

impl PmuIntrMap {
    pub const fn pmu_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_pmu_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EfuseIntrMap(pub u32);

impl EfuseIntrMap {
    pub const fn efuse_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_efuse_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpRtcTimerIntrMap(pub u32);

impl LpRtcTimerIntrMap {
    pub const fn lp_rtc_timer_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_lp_rtc_timer_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpUartIntrMap(pub u32);

impl LpUartIntrMap {
    pub const fn lp_uart_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_lp_uart_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpI2cIntrMap(pub u32);

impl LpI2cIntrMap {
    pub const fn lp_i2c_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_lp_i2c_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpWdtIntrMap(pub u32);

impl LpWdtIntrMap {
    pub const fn lp_wdt_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_lp_wdt_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpPeriTimeoutIntrMap(pub u32);

impl LpPeriTimeoutIntrMap {
    pub const fn lp_peri_timeout_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_lp_peri_timeout_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpApmMIntrMap(pub u32);

impl LpApmMIntrMap {
    pub const fn lp_apm_m_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_lp_apm_m_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CpuIntrFromCpuMap(pub u32);

impl CpuIntrFromCpuMap {
    pub const fn cpu_intr_from_cpu_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_cpu_intr_from_cpu_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AssistDebugIntrMap(pub u32);

impl AssistDebugIntrMap {
    pub const fn assist_debug_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_assist_debug_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TraceIntrMap(pub u32);

impl TraceIntrMap {
    pub const fn trace_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_trace_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CacheIntrMap(pub u32);

impl CacheIntrMap {
    pub const fn cache_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_cache_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CpuPeriTimeoutIntrMap(pub u32);

impl CpuPeriTimeoutIntrMap {
    pub const fn cpu_peri_timeout_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_cpu_peri_timeout_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioInterruptProMap(pub u32);

impl GpioInterruptProMap {
    pub const fn gpio_interrupt_pro_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_gpio_interrupt_pro_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioInterruptProNmiMap(pub u32);

impl GpioInterruptProNmiMap {
    pub const fn gpio_interrupt_pro_nmi_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_gpio_interrupt_pro_nmi_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PauIntrMap(pub u32);

impl PauIntrMap {
    pub const fn pau_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_pau_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpPeriTimeoutIntrMap(pub u32);

impl HpPeriTimeoutIntrMap {
    pub const fn hp_peri_timeout_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_hp_peri_timeout_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ModemPeriTimeoutIntrMap(pub u32);

impl ModemPeriTimeoutIntrMap {
    pub const fn modem_peri_timeout_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_modem_peri_timeout_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpApmMIntrMap(pub u32);

impl HpApmMIntrMap {
    pub const fn hp_apm_m_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_hp_apm_m_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpApm0IntrMap(pub u32);

impl LpApm0IntrMap {
    pub const fn lp_apm0_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_lp_apm0_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MspiIntrMap(pub u32);

impl MspiIntrMap {
    pub const fn mspi_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_mspi_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2sIntrMap(pub u32);

impl I2sIntrMap {
    pub const fn i2s_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_i2s_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Uhci0IntrMap(pub u32);

impl Uhci0IntrMap {
    pub const fn uhci0_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_uhci0_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UartIntrMap(pub u32);

impl UartIntrMap {
    pub const fn uart_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_uart_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LedcIntrMap(pub u32);

impl LedcIntrMap {
    pub const fn ledc_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_ledc_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CanIntrMap(pub u32);

impl CanIntrMap {
    pub const fn can_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_can_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbIntrMap(pub u32);

impl UsbIntrMap {
    pub const fn usb_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_usb_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RmtIntrMap(pub u32);

impl RmtIntrMap {
    pub const fn rmt_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_rmt_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2cExt0IntrMap(pub u32);

impl I2cExt0IntrMap {
    pub const fn i2c_ext0_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_i2c_ext0_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Tg0TIntrMap(pub u32);

impl Tg0TIntrMap {
    pub const fn tg0_t_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_tg0_t_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TgWdtIntrMap(pub u32);

impl TgWdtIntrMap {
    pub const fn tg_wdt_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_tg_wdt_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Tg1TIntrMap(pub u32);

impl Tg1TIntrMap {
    pub const fn tg1_t_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_tg1_t_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SystimerTargetIntrMap(pub u32);

impl SystimerTargetIntrMap {
    pub const fn systimer_target_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_systimer_target_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ApbAdcIntrMap(pub u32);

impl ApbAdcIntrMap {
    pub const fn apb_adc_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_apb_adc_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PwmIntrMap(pub u32);

impl PwmIntrMap {
    pub const fn pwm_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_pwm_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PcntIntrMap(pub u32);

impl PcntIntrMap {
    pub const fn pcnt_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_pcnt_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ParlIoIntrMap(pub u32);

impl ParlIoIntrMap {
    pub const fn parl_io_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_parl_io_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcIntrMap(pub u32);

impl SlcIntrMap {
    pub const fn slc_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_slc_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaInChIntrMap(pub u32);

impl DmaInChIntrMap {
    pub const fn dma_in_ch_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_dma_in_ch_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaOutChIntrMap(pub u32);

impl DmaOutChIntrMap {
    pub const fn dma_out_ch_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_dma_out_ch_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Gpspi2IntrMap(pub u32);

impl Gpspi2IntrMap {
    pub const fn gpspi2_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_gpspi2_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AesIntrMap(pub u32);

impl AesIntrMap {
    pub const fn aes_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_aes_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ShaIntrMap(pub u32);

impl ShaIntrMap {
    pub const fn sha_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_sha_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RsaIntrMap(pub u32);

impl RsaIntrMap {
    pub const fn rsa_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_rsa_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EccIntrMap(pub u32);

impl EccIntrMap {
    pub const fn ecc_intr_map(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_ecc_intr_map(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntStatusReg(pub u32);

impl IntStatusReg {
    pub const fn int_status(self) -> u32 { get(self.0, 0, 32) }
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

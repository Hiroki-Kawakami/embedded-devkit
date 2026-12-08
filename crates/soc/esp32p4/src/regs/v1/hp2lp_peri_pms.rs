/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/hp2lp_peri_pms_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Hp2lpPeriPms {
    address: usize,
}

impl Hp2lpPeriPms {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn hp2lp_peri_pms_date(self) -> Reg<Hp2lpPeriPmsDate, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn hp2lp_peri_pms_clk_en(self) -> Reg<Hp2lpPeriPmsClkEn, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn hp_core_mm_pms_reg0(self, n: usize) -> Reg<HpCoreMmPmsReg0, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x8 + n * 0x8) } }
    pub const fn hp_core_um_pms_reg0(self, n: usize) -> Reg<HpCoreUmPmsReg0, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xc + n * 0x8) } }
    pub const fn regdma_lp_peri_pms(self) -> Reg<RegdmaLpPeriPms, RW> { unsafe { Reg::new(self.address + 0x18) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Hp2lpPeriPmsDate(pub u32);

impl Hp2lpPeriPmsDate {
    pub const fn hp2lp_peri_pms_date(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_hp2lp_peri_pms_date(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Hp2lpPeriPmsClkEn(pub u32);

impl Hp2lpPeriPmsClkEn {
    pub const fn hp2lp_peri_pms_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_hp2lp_peri_pms_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpCoreMmPmsReg0(pub u32);

impl HpCoreMmPmsReg0 {
    pub const fn hp_core_mm_lp_sysreg_allow(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_hp_core_mm_lp_sysreg_allow(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn hp_core_mm_lp_aonclkrst_allow(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_hp_core_mm_lp_aonclkrst_allow(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn hp_core_mm_lp_timer_allow(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_hp_core_mm_lp_timer_allow(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn hp_core_mm_lp_anaperi_allow(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_hp_core_mm_lp_anaperi_allow(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn hp_core_mm_lp_pmu_allow(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_hp_core_mm_lp_pmu_allow(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn hp_core_mm_lp_wdt_allow(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_hp_core_mm_lp_wdt_allow(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn hp_core_mm_lp_mailbox_allow(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_hp_core_mm_lp_mailbox_allow(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn hp_core_mm_lp_rtc_allow(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_hp_core_mm_lp_rtc_allow(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn hp_core_mm_lp_periclkrst_allow(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_hp_core_mm_lp_periclkrst_allow(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn hp_core_mm_lp_uart_allow(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_hp_core_mm_lp_uart_allow(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn hp_core_mm_lp_i2c_allow(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_hp_core_mm_lp_i2c_allow(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn hp_core_mm_lp_spi_allow(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_hp_core_mm_lp_spi_allow(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn hp_core_mm_lp_i2cmst_allow(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_hp_core_mm_lp_i2cmst_allow(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn hp_core_mm_lp_i2s_allow(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_hp_core_mm_lp_i2s_allow(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn hp_core_mm_lp_adc_allow(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_hp_core_mm_lp_adc_allow(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn hp_core_mm_lp_touch_allow(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_hp_core_mm_lp_touch_allow(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn hp_core_mm_lp_iomux_allow(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_hp_core_mm_lp_iomux_allow(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn hp_core_mm_lp_intr_allow(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_hp_core_mm_lp_intr_allow(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn hp_core_mm_lp_efuse_allow(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_hp_core_mm_lp_efuse_allow(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn hp_core_mm_lp_pms_allow(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_hp_core_mm_lp_pms_allow(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn hp_core_mm_hp2lp_pms_allow(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_hp_core_mm_hp2lp_pms_allow(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn hp_core_mm_lp_tsens_allow(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_hp_core_mm_lp_tsens_allow(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn hp_core_mm_lp_huk_allow(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_hp_core_mm_lp_huk_allow(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn hp_core_mm_lp_sram_allow(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_hp_core_mm_lp_sram_allow(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpCoreUmPmsReg0(pub u32);

impl HpCoreUmPmsReg0 {
    pub const fn hp_core_um_lp_sysreg_allow(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_hp_core_um_lp_sysreg_allow(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn hp_core_um_lp_aonclkrst_allow(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_hp_core_um_lp_aonclkrst_allow(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn hp_core_um_lp_timer_allow(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_hp_core_um_lp_timer_allow(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn hp_core_um_lp_anaperi_allow(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_hp_core_um_lp_anaperi_allow(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn hp_core_um_lp_pmu_allow(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_hp_core_um_lp_pmu_allow(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn hp_core_um_lp_wdt_allow(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_hp_core_um_lp_wdt_allow(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn hp_core_um_lp_mailbox_allow(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_hp_core_um_lp_mailbox_allow(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn hp_core_um_lp_rtc_allow(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_hp_core_um_lp_rtc_allow(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn hp_core_um_lp_periclkrst_allow(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_hp_core_um_lp_periclkrst_allow(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn hp_core_um_lp_uart_allow(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_hp_core_um_lp_uart_allow(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn hp_core_um_lp_i2c_allow(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_hp_core_um_lp_i2c_allow(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn hp_core_um_lp_spi_allow(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_hp_core_um_lp_spi_allow(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn hp_core_um_lp_i2cmst_allow(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_hp_core_um_lp_i2cmst_allow(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn hp_core_um_lp_i2s_allow(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_hp_core_um_lp_i2s_allow(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn hp_core_um_lp_adc_allow(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_hp_core_um_lp_adc_allow(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn hp_core_um_lp_touch_allow(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_hp_core_um_lp_touch_allow(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn hp_core_um_lp_iomux_allow(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_hp_core_um_lp_iomux_allow(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn hp_core_um_lp_intr_allow(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_hp_core_um_lp_intr_allow(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn hp_core_um_lp_efuse_allow(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_hp_core_um_lp_efuse_allow(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn hp_core_um_lp_pms_allow(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_hp_core_um_lp_pms_allow(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn hp_core_um_hp2lp_pms_allow(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_hp_core_um_hp2lp_pms_allow(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn hp_core_um_lp_tsens_allow(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_hp_core_um_lp_tsens_allow(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn hp_core_um_lp_huk_allow(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_hp_core_um_lp_huk_allow(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn hp_core_um_lp_sram_allow(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_hp_core_um_lp_sram_allow(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegdmaLpPeriPms(pub u32);

impl RegdmaLpPeriPms {
    pub const fn regdma_peri_lp_sram_allow(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_regdma_peri_lp_sram_allow(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn regdma_peri_lp_peri_allow(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_regdma_peri_lp_peri_allow(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

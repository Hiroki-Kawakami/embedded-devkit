/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/lp_intr_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct LpIntr {
    address: usize,
}

impl LpIntr {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn sw_int_raw(self) -> Reg<SwIntRaw, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn sw_int_st(self) -> Reg<SwIntSt, R> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn sw_int_ena(self) -> Reg<SwIntEna, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn sw_int_clr(self) -> Reg<SwIntClr, W> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn status(self) -> Reg<Status, R> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SwIntRaw(pub u32);

impl SwIntRaw {
    pub const fn lp_sw_int_raw(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lp_sw_int_raw(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SwIntSt(pub u32);

impl SwIntSt {
    pub const fn lp_sw_int_st(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SwIntEna(pub u32);

impl SwIntEna {
    pub const fn lp_sw_int_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lp_sw_int_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SwIntClr(pub u32);

impl SwIntClr {
    pub const fn set_lp_sw_int_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status(pub u32);

impl Status {
    pub const fn lp_huk_intr_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn sysreg_intr_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn lp_sw_intr_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn lp_efuse_intr_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn lp_uart_intr_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn lp_tsens_intr_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn lp_touch_intr_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn lp_spi_intr_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn lp_i2s_intr_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn lp_i2c_intr_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn lp_gpio_intr_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn lp_adc_intr_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn anaperi_intr_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn pmu_reg_1_intr_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn pmu_reg_0_intr_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn mb_lp_intr_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn mb_hp_intr_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn lp_timer_reg_1_intr_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn lp_timer_reg_0_intr_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn lp_wdt_intr_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn lp_rtc_intr_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn hp_intr_st(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

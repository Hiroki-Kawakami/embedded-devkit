/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/lp_io_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct LpIo {
    address: usize,
}

impl LpIo {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn out_data(self) -> Reg<OutData, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn out_data_w1ts(self) -> Reg<OutDataW1ts, W> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn out_data_w1tc(self) -> Reg<OutDataW1tc, W> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn out_enable(self) -> Reg<OutEnable, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn out_enable_w1ts(self) -> Reg<OutEnableW1ts, W> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn out_enable_w1tc(self) -> Reg<OutEnableW1tc, W> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn status(self) -> Reg<Status, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn status_w1ts(self) -> Reg<StatusW1ts, W> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn status_w1tc(self) -> Reg<StatusW1tc, W> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn r#in(self) -> Reg<In, R> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn pin(self, n: usize) -> Reg<Pin, RW> { assert!(n < 8); unsafe { Reg::new(self.address + 0x28 + n * 0x4) } }
    pub const fn gpio(self, n: usize) -> Reg<Gpio, RW> { assert!(n < 8); unsafe { Reg::new(self.address + 0x48 + n * 0x4) } }
    pub const fn status_interrupt(self) -> Reg<StatusInterrupt, R> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn debug_sel0(self) -> Reg<DebugSel0, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn debug_sel1(self) -> Reg<DebugSel1, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn lpi2c(self) -> Reg<Lpi2c, RW> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutData(pub u32);

impl OutData {
    pub const fn lp_gpio_out_data(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_lp_gpio_out_data(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutDataW1ts(pub u32);

impl OutDataW1ts {
    pub const fn set_lp_gpio_out_data_w1ts(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutDataW1tc(pub u32);

impl OutDataW1tc {
    pub const fn set_lp_gpio_out_data_w1tc(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutEnable(pub u32);

impl OutEnable {
    pub const fn lp_gpio_enable(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_lp_gpio_enable(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutEnableW1ts(pub u32);

impl OutEnableW1ts {
    pub const fn set_lp_gpio_enable_w1ts(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutEnableW1tc(pub u32);

impl OutEnableW1tc {
    pub const fn set_lp_gpio_enable_w1tc(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status(pub u32);

impl Status {
    pub const fn lp_gpio_status_interrupt(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_lp_gpio_status_interrupt(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct StatusW1ts(pub u32);

impl StatusW1ts {
    pub const fn set_lp_gpio_status_w1ts(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct StatusW1tc(pub u32);

impl StatusW1tc {
    pub const fn set_lp_gpio_status_w1tc(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct In(pub u32);

impl In {
    pub const fn lp_gpio_in_data_next(self) -> u32 { get(self.0, 0, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pin(pub u32);

impl Pin {
    pub const fn lp_gpio_sync_bypass(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_lp_gpio_sync_bypass(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn lp_gpio_pad_driver(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_lp_gpio_pad_driver(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_lp_gpio_edge_wakeup_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn lp_gpio_int_type(self) -> u32 { get(self.0, 7, 3) }
    pub const fn set_lp_gpio_int_type(&mut self, value: u32) { set(&mut self.0, 7, 3, value) }
    pub const fn lp_gpio_wakeup_enable(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_lp_gpio_wakeup_enable(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn lp_gpio_filter_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_lp_gpio_filter_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Gpio(pub u32);

impl Gpio {
    pub const fn lp_gpio_mcu_oe(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lp_gpio_mcu_oe(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn lp_gpio_slp_sel(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_lp_gpio_slp_sel(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn lp_gpio_mcu_wpd(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_lp_gpio_mcu_wpd(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn lp_gpio_mcu_wpu(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_lp_gpio_mcu_wpu(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn lp_gpio_mcu_ie(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_lp_gpio_mcu_ie(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn lp_gpio_mcu_drv(self) -> u32 { get(self.0, 5, 2) }
    pub const fn set_lp_gpio_mcu_drv(&mut self, value: u32) { set(&mut self.0, 5, 2, value) }
    pub const fn lp_gpio_fun_wpd(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_lp_gpio_fun_wpd(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn lp_gpio_fun_wpu(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_lp_gpio_fun_wpu(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn lp_gpio_fun_ie(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_lp_gpio_fun_ie(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn lp_gpio_fun_drv(self) -> u32 { get(self.0, 10, 2) }
    pub const fn set_lp_gpio_fun_drv(&mut self, value: u32) { set(&mut self.0, 10, 2, value) }
    pub const fn lp_gpio_mcu_sel(self) -> u32 { get(self.0, 12, 3) }
    pub const fn set_lp_gpio_mcu_sel(&mut self, value: u32) { set(&mut self.0, 12, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct StatusInterrupt(pub u32);

impl StatusInterrupt {
    pub const fn lp_gpio_status_interrupt_next(self) -> u32 { get(self.0, 0, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DebugSel0(pub u32);

impl DebugSel0 {
    pub const fn lp_debug_sel0(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_lp_debug_sel0(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn lp_debug_sel1(self) -> u32 { get(self.0, 7, 7) }
    pub const fn set_lp_debug_sel1(&mut self, value: u32) { set(&mut self.0, 7, 7, value) }
    pub const fn lp_debug_sel2(self) -> u32 { get(self.0, 14, 7) }
    pub const fn set_lp_debug_sel2(&mut self, value: u32) { set(&mut self.0, 14, 7, value) }
    pub const fn lp_debug_sel3(self) -> u32 { get(self.0, 21, 7) }
    pub const fn set_lp_debug_sel3(&mut self, value: u32) { set(&mut self.0, 21, 7, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DebugSel1(pub u32);

impl DebugSel1 {
    pub const fn lp_debug_sel4(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_lp_debug_sel4(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Lpi2c(pub u32);

impl Lpi2c {
    pub const fn lp_i2c_sda_ie(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_lp_i2c_sda_ie(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn lp_i2c_scl_ie(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lp_i2c_scl_ie(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn lp_io_date(self) -> u32 { get(self.0, 0, 31) }
    pub const fn set_lp_io_date(&mut self, value: u32) { set(&mut self.0, 0, 31, value) }
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

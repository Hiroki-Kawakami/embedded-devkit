/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/lp_gpio_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct LpGpio {
    address: usize,
}

impl LpGpio {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn clk_en(self) -> Reg<ClkEn, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn ver_date(self) -> Reg<VerDate, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn out(self) -> Reg<Out, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn out_w1ts(self) -> Reg<OutW1ts, W> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn out_w1tc(self) -> Reg<OutW1tc, W> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn enable(self) -> Reg<Enable, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn enable_w1ts(self) -> Reg<EnableW1ts, W> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn enable_w1tc(self) -> Reg<EnableW1tc, W> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn status(self) -> Reg<Status, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn status_w1ts(self) -> Reg<StatusW1ts, W> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn status_w1tc(self) -> Reg<StatusW1tc, W> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn status_next(self) -> Reg<StatusNext, R> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn r#in(self) -> Reg<In, R> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn pin0(self) -> Reg<Pin0, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn pin(self, n: usize) -> Reg<Pin, RW> { assert!(1 <= n && n < 16); unsafe { Reg::new(self.address + 0x38 + (n - 1) * 0x4) } }
    pub const fn func_in_sel_cfg(self, n: usize) -> Reg<FuncInSelCfg, RW> { assert!(n < 14); unsafe { Reg::new(self.address + 0x74 + n * 0x4) } }
    pub const fn func_out_sel_cfg(self, n: usize) -> Reg<FuncOutSelCfg, RW> { assert!(n < 16); unsafe { Reg::new(self.address + 0xf4 + n * 0x4) } }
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
pub struct VerDate(pub u32);

impl VerDate {
    pub const fn reg_ver_date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_reg_ver_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Out(pub u32);

impl Out {
    pub const fn reg_gpio_out_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_reg_gpio_out_data(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutW1ts(pub u32);

impl OutW1ts {
    pub const fn set_reg_gpio_out_data_w1ts(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutW1tc(pub u32);

impl OutW1tc {
    pub const fn set_reg_gpio_out_data_w1tc(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Enable(pub u32);

impl Enable {
    pub const fn reg_gpio_enable_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_reg_gpio_enable_data(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EnableW1ts(pub u32);

impl EnableW1ts {
    pub const fn set_reg_gpio_enable_data_w1ts(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EnableW1tc(pub u32);

impl EnableW1tc {
    pub const fn set_reg_gpio_enable_data_w1tc(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status(pub u32);

impl Status {
    pub const fn reg_gpio_status_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_reg_gpio_status_data(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct StatusW1ts(pub u32);

impl StatusW1ts {
    pub const fn set_reg_gpio_status_data_w1ts(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct StatusW1tc(pub u32);

impl StatusW1tc {
    pub const fn set_reg_gpio_status_data_w1tc(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct StatusNext(pub u32);

impl StatusNext {
    pub const fn reg_gpio_status_interrupt_next(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct In(pub u32);

impl In {
    pub const fn reg_gpio_in_data_next(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pin0(pub u32);

impl Pin0 {
    pub const fn reg_gpio_pin0_wakeup_enable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_gpio_pin0_wakeup_enable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_gpio_pin0_int_type(self) -> u32 { get(self.0, 1, 3) }
    pub const fn set_reg_gpio_pin0_int_type(&mut self, value: u32) { set(&mut self.0, 1, 3, value) }
    pub const fn reg_gpio_pin0_pad_driver(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_gpio_pin0_pad_driver(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_reg_gpio_pin0_edge_wakeup_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pin(pub u32);

impl Pin {
    pub const fn reg_gpio_pin_wakeup_enable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_gpio_pin_wakeup_enable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_gpio_pin_int_type(self) -> u32 { get(self.0, 1, 3) }
    pub const fn set_reg_gpio_pin_int_type(&mut self, value: u32) { set(&mut self.0, 1, 3, value) }
    pub const fn reg_gpio_pin_pad_driver(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_gpio_pin_pad_driver(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_reg_gpi_pin0_edge_wakeup_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FuncInSelCfg(pub u32);

impl FuncInSelCfg {
    pub const fn reg_gpio_func_in_inv_sel(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_gpio_func_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_gpio_sig_in_sel(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_gpio_sig_in_sel(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_gpio_func_in_sel(self) -> u32 { get(self.0, 2, 6) }
    pub const fn set_reg_gpio_func_in_sel(&mut self, value: u32) { set(&mut self.0, 2, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FuncOutSelCfg(pub u32);

impl FuncOutSelCfg {
    pub const fn reg_gpio_func_oe_inv_sel(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_gpio_func_oe_inv_sel(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_gpio_func_oe_sel(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_gpio_func_oe_sel(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_gpio_func_out_inv_sel(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_gpio_func_out_inv_sel(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_gpio_func_out_sel(self) -> u32 { get(self.0, 3, 6) }
    pub const fn set_reg_gpio_func_out_sel(&mut self, value: u32) { set(&mut self.0, 3, 6, value) }
}

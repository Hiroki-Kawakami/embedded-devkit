/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/usb_wrap_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct UsbWrap {
    address: usize,
}

impl UsbWrap {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn otg_conf(self) -> Reg<OtgConf, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn date(self) -> Reg<Date, R> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OtgConf(pub u32);

impl OtgConf {
    pub const fn srp_sessend_override(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_srp_sessend_override(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn srp_sessend_value(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_srp_sessend_value(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn phy_sel(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_phy_sel(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn dfifo_force_pd(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_dfifo_force_pd(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn dbnce_fltr_bypass(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_dbnce_fltr_bypass(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn exchg_pins_override(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_exchg_pins_override(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn exchg_pins(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_exchg_pins(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn vrefh(self) -> u32 { get(self.0, 7, 2) }
    pub const fn set_vrefh(&mut self, value: u32) { set(&mut self.0, 7, 2, value) }
    pub const fn vrefl(self) -> u32 { get(self.0, 9, 2) }
    pub const fn set_vrefl(&mut self, value: u32) { set(&mut self.0, 9, 2, value) }
    pub const fn vref_override(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_vref_override(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn pad_pull_override(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_pad_pull_override(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn dp_pullup(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_dp_pullup(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn dp_pulldown(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_dp_pulldown(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn dm_pullup(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_dm_pullup(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn dm_pulldown(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_dm_pulldown(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn pullup_value(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_pullup_value(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn usb_pad_enable(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_usb_pad_enable(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn ahb_clk_force_on(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_ahb_clk_force_on(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn phy_clk_force_on(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_phy_clk_force_on(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn dfifo_force_pu(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_dfifo_force_pu(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn usb_wrap_date(self) -> u32 { get(self.0, 0, 32) }
}

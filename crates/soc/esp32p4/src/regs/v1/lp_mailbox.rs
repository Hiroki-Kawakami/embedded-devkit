/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/lp_mailbox_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct LpMailbox {
    address: usize,
}

impl LpMailbox {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn message(self, n: usize) -> Reg<Message, RW> { assert!(n < 16); unsafe { Reg::new(self.address + 0x0 + n * 0x4) } }
    pub const fn lp_int_raw(self) -> Reg<LpIntRaw, R> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn lp_int_st(self) -> Reg<LpIntSt, R> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn lp_int_ena(self) -> Reg<LpIntEna, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn lp_int_clr(self) -> Reg<LpIntClr, W> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn hp_int_raw(self) -> Reg<HpIntRaw, R> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn hp_int_st(self) -> Reg<HpIntSt, R> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn hp_int_ena(self) -> Reg<HpIntEna, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn hp_int_clr(self) -> Reg<HpIntClr, W> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn reg_clk_en(self) -> Reg<RegClkEn, RW> { unsafe { Reg::new(self.address + 0x60) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Message(pub u32);

impl Message {
    pub const fn message(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_message(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntRaw(pub u32);

impl LpIntRaw {
    pub const fn lp_0_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn lp_1_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn lp_2_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn lp_3_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn lp_4_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn lp_5_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn lp_6_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn lp_7_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn lp_8_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn lp_9_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn lp_10_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn lp_11_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn lp_12_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn lp_13_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn lp_14_int_raw(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn lp_15_int_raw(self) -> bool { get(self.0, 15, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntSt(pub u32);

impl LpIntSt {
    pub const fn lp_0_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn lp_1_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn lp_2_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn lp_3_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn lp_4_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn lp_5_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn lp_6_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn lp_7_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn lp_8_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn lp_9_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn lp_10_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn lp_11_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn lp_12_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn lp_13_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn lp_14_int_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn lp_15_int_st(self) -> bool { get(self.0, 15, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntEna(pub u32);

impl LpIntEna {
    pub const fn lp_0_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lp_0_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn lp_1_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_lp_1_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn lp_2_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_lp_2_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn lp_3_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_lp_3_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn lp_4_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_lp_4_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn lp_5_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_lp_5_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn lp_6_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_lp_6_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn lp_7_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_lp_7_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn lp_8_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_lp_8_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn lp_9_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_lp_9_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn lp_10_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_lp_10_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn lp_11_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_lp_11_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn lp_12_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_lp_12_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn lp_13_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_lp_13_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn lp_14_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_lp_14_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn lp_15_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_lp_15_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntClr(pub u32);

impl LpIntClr {
    pub const fn set_lp_0_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_lp_1_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_lp_2_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_lp_3_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_lp_4_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_lp_5_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_lp_6_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_lp_7_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_lp_8_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_lp_9_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_lp_10_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_lp_11_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_lp_12_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_lp_13_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_lp_14_int_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_lp_15_int_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpIntRaw(pub u32);

impl HpIntRaw {
    pub const fn hp_0_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn hp_1_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn hp_2_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn hp_3_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn hp_4_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn hp_5_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn hp_6_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn hp_7_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn hp_8_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn hp_9_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn hp_10_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn hp_11_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn hp_12_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn hp_13_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn hp_14_int_raw(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn hp_15_int_raw(self) -> bool { get(self.0, 15, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpIntSt(pub u32);

impl HpIntSt {
    pub const fn hp_0_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn hp_1_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn hp_2_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn hp_3_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn hp_4_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn hp_5_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn hp_6_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn hp_7_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn hp_8_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn hp_9_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn hp_10_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn hp_11_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn hp_12_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn hp_13_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn hp_14_int_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn hp_15_int_st(self) -> bool { get(self.0, 15, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpIntEna(pub u32);

impl HpIntEna {
    pub const fn hp_0_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_hp_0_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn hp_1_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_hp_1_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn hp_2_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_hp_2_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn hp_3_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_hp_3_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn hp_4_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_hp_4_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn hp_5_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_hp_5_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn hp_6_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_hp_6_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn hp_7_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_hp_7_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn hp_8_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_hp_8_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn hp_9_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_hp_9_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn hp_10_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_hp_10_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn hp_11_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_hp_11_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn hp_12_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_hp_12_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn hp_13_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_hp_13_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn hp_14_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_hp_14_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn hp_15_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_hp_15_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpIntClr(pub u32);

impl HpIntClr {
    pub const fn set_hp_0_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_hp_1_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_hp_2_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_hp_3_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_hp_4_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_hp_5_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_hp_6_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_hp_7_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_hp_8_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_hp_9_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_hp_10_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_hp_11_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_hp_12_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_hp_13_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_hp_14_int_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_hp_15_int_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegClkEn(pub u32);

impl RegClkEn {
    pub const fn reg_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/lp_analog_peri_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct LpAnalogPeri {
    address: usize,
}

impl LpAnalogPeri {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn bod_mode0_cntl(self) -> Reg<BodMode0Cntl, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn bod_mode1_cntl(self) -> Reg<BodMode1Cntl, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn fib_enable(self) -> Reg<FibEnable, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn lp_int_raw(self) -> Reg<LpIntRaw, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn lp_int_st(self) -> Reg<LpIntSt, R> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn lp_int_ena(self) -> Reg<LpIntEna, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn lp_int_clr(self) -> Reg<LpIntClr, W> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BodMode0Cntl(pub u32);

impl BodMode0Cntl {
    pub const fn bod_mode0_close_flash_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_bod_mode0_close_flash_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn bod_mode0_pd_rf_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_bod_mode0_pd_rf_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn bod_mode0_intr_wait(self) -> u32 { get(self.0, 8, 10) }
    pub const fn set_bod_mode0_intr_wait(&mut self, value: u32) { set(&mut self.0, 8, 10, value) }
    pub const fn bod_mode0_reset_wait(self) -> u32 { get(self.0, 18, 10) }
    pub const fn set_bod_mode0_reset_wait(&mut self, value: u32) { set(&mut self.0, 18, 10, value) }
    pub const fn bod_mode0_cnt_clr(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_bod_mode0_cnt_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn bod_mode0_intr_ena(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_bod_mode0_intr_ena(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn bod_mode0_reset_sel(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_bod_mode0_reset_sel(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn bod_mode0_reset_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_bod_mode0_reset_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BodMode1Cntl(pub u32);

impl BodMode1Cntl {
    pub const fn bod_mode1_reset_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_bod_mode1_reset_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FibEnable(pub u32);

impl FibEnable {
    pub const fn ana_fib_ena(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ana_fib_ena(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn bod_mode0_int_raw(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_bod_mode0_int_raw(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn bod_mode0_int_st(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn bod_mode0_int_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_bod_mode0_int_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_bod_mode0_int_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntRaw(pub u32);

impl LpIntRaw {
    pub const fn bod_mode0_lp_int_raw(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_bod_mode0_lp_int_raw(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntSt(pub u32);

impl LpIntSt {
    pub const fn bod_mode0_lp_int_st(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntEna(pub u32);

impl LpIntEna {
    pub const fn bod_mode0_lp_int_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_bod_mode0_lp_int_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntClr(pub u32);

impl LpIntClr {
    pub const fn set_bod_mode0_lp_int_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn lp_analog_peri_lp_ana_date(self) -> u32 { get(self.0, 0, 31) }
    pub const fn set_lp_analog_peri_lp_ana_date(&mut self, value: u32) { set(&mut self.0, 0, 31, value) }
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

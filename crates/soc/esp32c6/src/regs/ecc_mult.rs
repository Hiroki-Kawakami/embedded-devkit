/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/ecc_mult_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct EccMult {
    address: usize,
}

impl EccMult {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn conf(self) -> Reg<Conf, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0xfc) } }
    pub const fn k_mem(self) -> Reg<KMem, RW> { unsafe { Reg::new(self.address + 0x100) } }
    pub const fn px_mem(self) -> Reg<PxMem, RW> { unsafe { Reg::new(self.address + 0x120) } }
    pub const fn py_mem(self) -> Reg<PyMem, RW> { unsafe { Reg::new(self.address + 0x140) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn calc_done_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_calc_done_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn calc_done_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn calc_done_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_calc_done_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_calc_done_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Conf(pub u32);

impl Conf {
    pub const fn start(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_start(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_reset(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn key_length(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_key_length(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn security_mode(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_security_mode(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn clk_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn work_mode(self) -> u32 { get(self.0, 5, 3) }
    pub const fn set_work_mode(&mut self, value: u32) { set(&mut self.0, 5, 3, value) }
    pub const fn verification_result(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn mem_clock_gate_force_on(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_mem_clock_gate_force_on(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct KMem(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PxMem(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PyMem(pub u32);

/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/rsa_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Rsa {
    address: usize,
}

impl Rsa {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn m_mem(self) -> Reg<MMem, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn z_mem(self) -> Reg<ZMem, RW> { unsafe { Reg::new(self.address + 0x200) } }
    pub const fn y_mem(self) -> Reg<YMem, RW> { unsafe { Reg::new(self.address + 0x400) } }
    pub const fn x_mem(self) -> Reg<XMem, RW> { unsafe { Reg::new(self.address + 0x600) } }
    pub const fn m_prime(self) -> Reg<MPrime, RW> { unsafe { Reg::new(self.address + 0x800) } }
    pub const fn mode(self) -> Reg<Mode, RW> { unsafe { Reg::new(self.address + 0x804) } }
    pub const fn query_clean(self) -> Reg<QueryClean, R> { unsafe { Reg::new(self.address + 0x808) } }
    pub const fn set_start_modexp(self) -> Reg<SetStartModexp, W> { unsafe { Reg::new(self.address + 0x80c) } }
    pub const fn set_start_modmult(self) -> Reg<SetStartModmult, W> { unsafe { Reg::new(self.address + 0x810) } }
    pub const fn set_start_mult(self) -> Reg<SetStartMult, W> { unsafe { Reg::new(self.address + 0x814) } }
    pub const fn query_idle(self) -> Reg<QueryIdle, R> { unsafe { Reg::new(self.address + 0x818) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x81c) } }
    pub const fn constant_time(self) -> Reg<ConstantTime, RW> { unsafe { Reg::new(self.address + 0x820) } }
    pub const fn search_enable(self) -> Reg<SearchEnable, RW> { unsafe { Reg::new(self.address + 0x824) } }
    pub const fn search_pos(self) -> Reg<SearchPos, RW> { unsafe { Reg::new(self.address + 0x828) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x82c) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x830) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MMem(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ZMem(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct YMem(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct XMem(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MPrime(pub u32);

impl MPrime {
    pub const fn m_prime(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_m_prime(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Mode(pub u32);

impl Mode {
    pub const fn mode(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_mode(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct QueryClean(pub u32);

impl QueryClean {
    pub const fn query_clean(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetStartModexp(pub u32);

impl SetStartModexp {
    pub const fn set_set_start_modexp(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetStartModmult(pub u32);

impl SetStartModmult {
    pub const fn set_set_start_modmult(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetStartMult(pub u32);

impl SetStartMult {
    pub const fn set_set_start_mult(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct QueryIdle(pub u32);

impl QueryIdle {
    pub const fn query_idle(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_clear_interrupt(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ConstantTime(pub u32);

impl ConstantTime {
    pub const fn constant_time(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_constant_time(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SearchEnable(pub u32);

impl SearchEnable {
    pub const fn search_enable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_search_enable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SearchPos(pub u32);

impl SearchPos {
    pub const fn search_pos(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_search_pos(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 30) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 30, value) }
}

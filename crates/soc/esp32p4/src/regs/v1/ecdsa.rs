/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/ecdsa_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Ecdsa {
    address: usize,
}

impl Ecdsa {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn conf(self) -> Reg<Conf, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn clk(self) -> Reg<Clk, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn start(self) -> Reg<Start, W> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn state(self) -> Reg<State, R> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn result(self) -> Reg<Result, R> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0xfc) } }
    pub const fn sha_mode(self) -> Reg<ShaMode, RW> { unsafe { Reg::new(self.address + 0x200) } }
    pub const fn sha_start(self) -> Reg<ShaStart, W> { unsafe { Reg::new(self.address + 0x210) } }
    pub const fn sha_continue(self) -> Reg<ShaContinue, W> { unsafe { Reg::new(self.address + 0x214) } }
    pub const fn sha_busy(self) -> Reg<ShaBusy, R> { unsafe { Reg::new(self.address + 0x218) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Conf(pub u32);

impl Conf {
    pub const fn work_mode(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_work_mode(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn ecc_curve(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ecc_curve(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn software_set_k(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_software_set_k(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn software_set_z(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_software_set_z(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn deterministic_k(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_deterministic_k(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn deterministic_loop(self) -> u32 { get(self.0, 6, 16) }
    pub const fn set_deterministic_loop(&mut self, value: u32) { set(&mut self.0, 6, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Clk(pub u32);

impl Clk {
    pub const fn clk_gate_force_on(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_gate_force_on(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn calc_done_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_calc_done_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn sha_release_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sha_release_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn calc_done_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn sha_release_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn calc_done_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_calc_done_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn sha_release_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sha_release_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_calc_done_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_sha_release_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Start(pub u32);

impl Start {
    pub const fn set_start(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_load_done(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_get_done(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct State(pub u32);

impl State {
    pub const fn busy(self) -> u32 { get(self.0, 0, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Result(pub u32);

impl Result {
    pub const fn operation_result(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn k_value_warning(self) -> bool { get(self.0, 1, 1) != 0 }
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
pub struct ShaMode(pub u32);

impl ShaMode {
    pub const fn sha_mode(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_sha_mode(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ShaStart(pub u32);

impl ShaStart {
    pub const fn set_sha_start(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ShaContinue(pub u32);

impl ShaContinue {
    pub const fn set_sha_continue(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ShaBusy(pub u32);

impl ShaBusy {
    pub const fn sha_busy(self) -> bool { get(self.0, 0, 1) != 0 }
}

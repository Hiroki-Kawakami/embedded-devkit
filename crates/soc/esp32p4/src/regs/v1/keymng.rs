/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/keymng_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Keymng {
    address: usize,
}

impl Keymng {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn clk(self) -> Reg<Clk, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn r#static(self) -> Reg<Static, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn lock(self) -> Reg<Lock, R> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn conf(self) -> Reg<Conf, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn start(self) -> Reg<Start, W> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn state(self) -> Reg<State, R> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn result(self) -> Reg<Result, R> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn key_vld(self) -> Reg<KeyVld, R> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn huk_vld(self) -> Reg<HukVld, R> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0xfc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Clk(pub u32);

impl Clk {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mem_cg_force_on(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mem_cg_force_on(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn prep_done_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_prep_done_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn proc_done_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_proc_done_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn post_done_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_post_done_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn prep_done_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn proc_done_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn post_done_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn prep_done_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_prep_done_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn proc_done_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_proc_done_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn post_done_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_post_done_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_prep_done_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_proc_done_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_post_done_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Static(pub u32);

impl Static {
    pub const fn rnd_switch_cycle(self) -> u32 { get(self.0, 4, 5) }
    pub const fn set_rnd_switch_cycle(&mut self, value: u32) { set(&mut self.0, 4, 5, value) }
    pub const fn use_sw_init_key(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_use_sw_init_key(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn xts_aes_key_len(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_xts_aes_key_len(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Lock(pub u32);

impl Lock {
    pub const fn rnd_switch_cycle_lock(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn use_sw_init_key_lock(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn xts_aes_key_len_lock(self) -> bool { get(self.0, 6, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Conf(pub u32);

impl Conf {
    pub const fn kgen_mode(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_kgen_mode(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn key_purpose(self) -> u32 { get(self.0, 3, 4) }
    pub const fn set_key_purpose(&mut self, value: u32) { set(&mut self.0, 3, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Start(pub u32);

impl Start {
    pub const fn set_start(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_continue(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct State(pub u32);

impl State {
    pub const fn state(self) -> u32 { get(self.0, 0, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Result(pub u32);

impl Result {
    pub const fn proc_result(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct KeyVld(pub u32);

impl KeyVld {
    pub const fn key_ecdsa_vld(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn key_xts_vld(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HukVld(pub u32);

impl HukVld {
    pub const fn huk_valid(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

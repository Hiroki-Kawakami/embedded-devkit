/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/systimer_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Systimer {
    address: usize,
}

impl Systimer {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn conf(self) -> Reg<Conf, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn unit_op(self, n: usize) -> Reg<UnitOp, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x4 + n * 0x4) } }
    pub const fn unit_load_hi(self, n: usize) -> Reg<UnitLoadHi, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xc + n * 0x8) } }
    pub const fn unit_load_lo(self, n: usize) -> Reg<UnitLoadLo, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x10 + n * 0x8) } }
    pub const fn target_hi(self, n: usize) -> Reg<TargetHi, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x1c + n * 0x8) } }
    pub const fn target_lo(self, n: usize) -> Reg<TargetLo, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x20 + n * 0x8) } }
    pub const fn target_conf(self, n: usize) -> Reg<TargetConf, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x34 + n * 0x4) } }
    pub const fn unit_value_hi(self, n: usize) -> Reg<UnitValueHi, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x40 + n * 0x8) } }
    pub const fn unit_value_lo(self, n: usize) -> Reg<UnitValueLo, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x44 + n * 0x8) } }
    pub const fn comp_load(self, n: usize) -> Reg<CompLoad, W> { assert!(n < 3); unsafe { Reg::new(self.address + 0x50 + n * 0x4) } }
    pub const fn unit_load(self, n: usize) -> Reg<UnitLoad, W> { assert!(n < 2); unsafe { Reg::new(self.address + 0x5c + n * 0x4) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn real_target_lo(self, n: usize) -> Reg<RealTargetLo, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x74 + n * 0x8) } }
    pub const fn real_target_hi(self, n: usize) -> Reg<RealTargetHi, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x78 + n * 0x8) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0xfc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Conf(pub u32);

impl Conf {
    pub const fn systimer_clk_fo(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_systimer_clk_fo(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn etm_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_etm_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn target2_work_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_target2_work_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn target1_work_en(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_target1_work_en(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn target0_work_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_target0_work_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn timer_unit1_core1_stall_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_timer_unit1_core1_stall_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn timer_unit1_core0_stall_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_timer_unit1_core0_stall_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn timer_unit0_core1_stall_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_timer_unit0_core1_stall_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn timer_unit0_core0_stall_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_timer_unit0_core0_stall_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn timer_unit1_work_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_timer_unit1_work_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn timer_unit0_work_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_timer_unit0_work_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UnitOp(pub u32);

impl UnitOp {
    pub const fn timer_unit_value_valid(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_timer_unit_value_valid(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_timer_unit_update(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UnitLoadHi(pub u32);

impl UnitLoadHi {
    pub const fn timer_unit_load_hi(self) -> u32 { get(self.0, 0, 20) }
    pub const fn set_timer_unit_load_hi(&mut self, value: u32) { set(&mut self.0, 0, 20, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UnitLoadLo(pub u32);

impl UnitLoadLo {
    pub const fn timer_unit_load_lo(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_timer_unit_load_lo(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TargetHi(pub u32);

impl TargetHi {
    pub const fn timer_target_hi(self) -> u32 { get(self.0, 0, 20) }
    pub const fn set_timer_target_hi(&mut self, value: u32) { set(&mut self.0, 0, 20, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TargetLo(pub u32);

impl TargetLo {
    pub const fn timer_target_lo(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_timer_target_lo(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TargetConf(pub u32);

impl TargetConf {
    pub const fn target_period(self) -> u32 { get(self.0, 0, 26) }
    pub const fn set_target_period(&mut self, value: u32) { set(&mut self.0, 0, 26, value) }
    pub const fn target_period_mode(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_target_period_mode(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn target_timer_unit_sel(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_target_timer_unit_sel(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UnitValueHi(pub u32);

impl UnitValueHi {
    pub const fn timer_unit_value_hi(self) -> u32 { get(self.0, 0, 20) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UnitValueLo(pub u32);

impl UnitValueLo {
    pub const fn timer_unit_value_lo(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CompLoad(pub u32);

impl CompLoad {
    pub const fn set_timer_comp_load(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UnitLoad(pub u32);

impl UnitLoad {
    pub const fn set_timer_unit_load(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn target0_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_target0_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn target1_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_target1_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn target2_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_target2_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn target0_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_target0_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn target1_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_target1_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn target2_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_target2_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_target0_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_target1_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_target2_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn target0_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn target1_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn target2_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RealTargetLo(pub u32);

impl RealTargetLo {
    pub const fn target_lo_ro(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RealTargetHi(pub u32);

impl RealTargetHi {
    pub const fn target_hi_ro(self) -> u32 { get(self.0, 0, 20) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

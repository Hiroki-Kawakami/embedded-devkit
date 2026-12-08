/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/trace_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Trace {
    address: usize,
}

impl Trace {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn mem_start_addr(self) -> Reg<MemStartAddr, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn mem_end_addr(self) -> Reg<MemEndAddr, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn mem_current_addr(self) -> Reg<MemCurrentAddr, R> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn mem_addr_update(self) -> Reg<MemAddrUpdate, W> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn fifo_status(self) -> Reg<FifoStatus, R> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn intr_ena(self) -> Reg<IntrEna, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn intr_raw(self) -> Reg<IntrRaw, R> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn intr_clr(self) -> Reg<IntrClr, W> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn trigger(self) -> Reg<Trigger, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn config(self) -> Reg<Config, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn filter_control(self) -> Reg<FilterControl, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn filter_match_control(self) -> Reg<FilterMatchControl, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn filter_comparator_control(self) -> Reg<FilterComparatorControl, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn filter_p_comparator_match(self) -> Reg<FilterPComparatorMatch, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn filter_s_comparator_match(self) -> Reg<FilterSComparatorMatch, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn resync_prolonged(self) -> Reg<ResyncProlonged, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn ahb_config(self) -> Reg<AhbConfig, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn clock_gate(self) -> Reg<ClockGate, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MemStartAddr(pub u32);

impl MemStartAddr {
    pub const fn mem_start_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_mem_start_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MemEndAddr(pub u32);

impl MemEndAddr {
    pub const fn mem_end_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_mem_end_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MemCurrentAddr(pub u32);

impl MemCurrentAddr {
    pub const fn mem_current_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MemAddrUpdate(pub u32);

impl MemAddrUpdate {
    pub const fn set_mem_current_addr_update(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FifoStatus(pub u32);

impl FifoStatus {
    pub const fn fifo_empty(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn work_status(self) -> u32 { get(self.0, 1, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntrEna(pub u32);

impl IntrEna {
    pub const fn fifo_overflow_intr_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_fifo_overflow_intr_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mem_full_intr_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mem_full_intr_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntrRaw(pub u32);

impl IntrRaw {
    pub const fn fifo_overflow_intr_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn mem_full_intr_raw(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntrClr(pub u32);

impl IntrClr {
    pub const fn set_fifo_overflow_intr_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_mem_full_intr_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Trigger(pub u32);

impl Trigger {
    pub const fn set_trigger_on(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_trigger_off(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mem_loop(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mem_loop(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn restart_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_restart_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Config(pub u32);

impl Config {
    pub const fn dm_trigger_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dm_trigger_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reset_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reset_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn halt_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_halt_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn stall_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_stall_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn full_address(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_full_address(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn implicit_except(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_implicit_except(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FilterControl(pub u32);

impl FilterControl {
    pub const fn filter_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_filter_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn match_comp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_match_comp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn match_privilege(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_match_privilege(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn match_ecause(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_match_ecause(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn match_interrupt(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_match_interrupt(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FilterMatchControl(pub u32);

impl FilterMatchControl {
    pub const fn match_choice_privilege(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_match_choice_privilege(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn match_value_interrupt(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_match_value_interrupt(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn match_choice_ecause(self) -> u32 { get(self.0, 2, 6) }
    pub const fn set_match_choice_ecause(&mut self, value: u32) { set(&mut self.0, 2, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FilterComparatorControl(pub u32);

impl FilterComparatorControl {
    pub const fn p_input(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_p_input(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn p_function(self) -> u32 { get(self.0, 2, 3) }
    pub const fn set_p_function(&mut self, value: u32) { set(&mut self.0, 2, 3, value) }
    pub const fn p_notify(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_p_notify(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn s_input(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_s_input(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn s_function(self) -> u32 { get(self.0, 10, 3) }
    pub const fn set_s_function(&mut self, value: u32) { set(&mut self.0, 10, 3, value) }
    pub const fn s_notify(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_s_notify(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn match_mode(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_match_mode(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FilterPComparatorMatch(pub u32);

impl FilterPComparatorMatch {
    pub const fn p_match(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_p_match(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FilterSComparatorMatch(pub u32);

impl FilterSComparatorMatch {
    pub const fn s_match(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_s_match(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ResyncProlonged(pub u32);

impl ResyncProlonged {
    pub const fn resync_prolonged(self) -> u32 { get(self.0, 0, 24) }
    pub const fn set_resync_prolonged(&mut self, value: u32) { set(&mut self.0, 0, 24, value) }
    pub const fn resync_mode(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_resync_mode(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AhbConfig(pub u32);

impl AhbConfig {
    pub const fn hburst(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_hburst(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn max_incr(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_max_incr(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClockGate(pub u32);

impl ClockGate {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

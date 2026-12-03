/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/assist_debug_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct AssistDebug {
    address: usize,
}

impl AssistDebug {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn core_0_intr_ena(self) -> Reg<Core0IntrEna, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn core_0_intr_raw(self) -> Reg<Core0IntrRaw, R> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn core_0_intr_rls(self) -> Reg<Core0IntrRls, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn core_0_intr_clr(self) -> Reg<Core0IntrClr, W> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn core_0_area_dram0_min(self, n: usize) -> Reg<Core0AreaDram0Min, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x10 + n * 0x8) } }
    pub const fn core_0_area_dram0_max(self, n: usize) -> Reg<Core0AreaDram0Max, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x14 + n * 0x8) } }
    pub const fn core_0_area_pif_min(self, n: usize) -> Reg<Core0AreaPifMin, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x20 + n * 0x8) } }
    pub const fn core_0_area_pif_max(self, n: usize) -> Reg<Core0AreaPifMax, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x24 + n * 0x8) } }
    pub const fn core_0_area_pc(self) -> Reg<Core0AreaPc, R> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn core_0_area_sp(self) -> Reg<Core0AreaSp, R> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn core_0_sp_min(self) -> Reg<Core0SpMin, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn core_0_sp_max(self) -> Reg<Core0SpMax, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn core_0_sp_pc(self) -> Reg<Core0SpPc, R> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn core_0_rcd_en(self) -> Reg<Core0RcdEn, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn core_0_rcd_pdebugpc(self) -> Reg<Core0RcdPdebugpc, R> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn core_0_rcd_pdebugsp(self) -> Reg<Core0RcdPdebugsp, R> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn core_0_iram0_exception_monitor(self, n: usize) -> Reg<Core0Iram0ExceptionMonitor, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x50 + n * 0x4) } }
    pub const fn core_0_dram0_exception_monitor_0(self) -> Reg<Core0Dram0ExceptionMonitor0, R> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn core_0_dram0_exception_monitor_1(self) -> Reg<Core0Dram0ExceptionMonitor1, R> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn core_0_dram0_exception_monitor_2(self) -> Reg<Core0Dram0ExceptionMonitor2, R> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn core_0_dram0_exception_monitor_3(self) -> Reg<Core0Dram0ExceptionMonitor3, R> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn core_x_iram0_dram0_exception_monitor(self, n: usize) -> Reg<CoreXIram0Dram0ExceptionMonitor, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x68 + n * 0x4) } }
    pub const fn core_0_lastpc_before_exception(self) -> Reg<Core0LastpcBeforeException, R> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn core_0_debug_mode(self) -> Reg<Core0DebugMode, R> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn clock_gate(self) -> Reg<ClockGate, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0IntrEna(pub u32);

impl Core0IntrEna {
    pub const fn core_0_area_dram0_0_rd_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_core_0_area_dram0_0_rd_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn core_0_area_dram0_0_wr_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_core_0_area_dram0_0_wr_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn core_0_area_dram0_1_rd_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_core_0_area_dram0_1_rd_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn core_0_area_dram0_1_wr_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_core_0_area_dram0_1_wr_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core_0_area_pif_0_rd_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core_0_area_pif_0_rd_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core_0_area_pif_0_wr_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core_0_area_pif_0_wr_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn core_0_area_pif_1_rd_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_core_0_area_pif_1_rd_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn core_0_area_pif_1_wr_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_core_0_area_pif_1_wr_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn core_0_sp_spill_min_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_core_0_sp_spill_min_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn core_0_sp_spill_max_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_core_0_sp_spill_max_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn core_0_iram0_exception_monitor_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_core_0_iram0_exception_monitor_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn core_0_dram0_exception_monitor_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_core_0_dram0_exception_monitor_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0IntrRaw(pub u32);

impl Core0IntrRaw {
    pub const fn core_0_area_dram0_0_rd_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn core_0_area_dram0_0_wr_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn core_0_area_dram0_1_rd_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn core_0_area_dram0_1_wr_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn core_0_area_pif_0_rd_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn core_0_area_pif_0_wr_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn core_0_area_pif_1_rd_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn core_0_area_pif_1_wr_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn core_0_sp_spill_min_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn core_0_sp_spill_max_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn core_0_iram0_exception_monitor_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn core_0_dram0_exception_monitor_raw(self) -> bool { get(self.0, 11, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0IntrRls(pub u32);

impl Core0IntrRls {
    pub const fn core_0_area_dram0_0_rd_rls(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_core_0_area_dram0_0_rd_rls(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn core_0_area_dram0_0_wr_rls(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_core_0_area_dram0_0_wr_rls(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn core_0_area_dram0_1_rd_rls(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_core_0_area_dram0_1_rd_rls(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn core_0_area_dram0_1_wr_rls(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_core_0_area_dram0_1_wr_rls(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core_0_area_pif_0_rd_rls(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core_0_area_pif_0_rd_rls(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core_0_area_pif_0_wr_rls(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core_0_area_pif_0_wr_rls(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn core_0_area_pif_1_rd_rls(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_core_0_area_pif_1_rd_rls(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn core_0_area_pif_1_wr_rls(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_core_0_area_pif_1_wr_rls(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn core_0_sp_spill_min_rls(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_core_0_sp_spill_min_rls(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn core_0_sp_spill_max_rls(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_core_0_sp_spill_max_rls(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn core_0_iram0_exception_monitor_rls(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_core_0_iram0_exception_monitor_rls(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn core_0_dram0_exception_monitor_rls(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_core_0_dram0_exception_monitor_rls(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0IntrClr(pub u32);

impl Core0IntrClr {
    pub const fn set_core_0_area_dram0_0_rd_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_core_0_area_dram0_0_wr_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_core_0_area_dram0_1_rd_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_core_0_area_dram0_1_wr_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_core_0_area_pif_0_rd_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_core_0_area_pif_0_wr_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_core_0_area_pif_1_rd_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_core_0_area_pif_1_wr_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_core_0_sp_spill_min_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_core_0_sp_spill_max_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_core_0_iram0_exception_monitor_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_core_0_dram0_exception_monitor_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0AreaDram0Min(pub u32);

impl Core0AreaDram0Min {
    pub const fn core_0_area_dram0_min(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_core_0_area_dram0_min(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0AreaDram0Max(pub u32);

impl Core0AreaDram0Max {
    pub const fn core_0_area_dram0_max(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_core_0_area_dram0_max(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0AreaPifMin(pub u32);

impl Core0AreaPifMin {
    pub const fn core_0_area_pif_min(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_core_0_area_pif_min(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0AreaPifMax(pub u32);

impl Core0AreaPifMax {
    pub const fn core_0_area_pif_max(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_core_0_area_pif_max(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0AreaPc(pub u32);

impl Core0AreaPc {
    pub const fn core_0_area_pc(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0AreaSp(pub u32);

impl Core0AreaSp {
    pub const fn core_0_area_sp(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0SpMin(pub u32);

impl Core0SpMin {
    pub const fn core_0_sp_min(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_core_0_sp_min(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0SpMax(pub u32);

impl Core0SpMax {
    pub const fn core_0_sp_max(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_core_0_sp_max(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0SpPc(pub u32);

impl Core0SpPc {
    pub const fn core_0_sp_pc(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0RcdEn(pub u32);

impl Core0RcdEn {
    pub const fn core_0_rcd_recorden(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_core_0_rcd_recorden(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn core_0_rcd_pdebugen(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_core_0_rcd_pdebugen(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0RcdPdebugpc(pub u32);

impl Core0RcdPdebugpc {
    pub const fn core_0_rcd_pdebugpc(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0RcdPdebugsp(pub u32);

impl Core0RcdPdebugsp {
    pub const fn core_0_rcd_pdebugsp(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0Iram0ExceptionMonitor(pub u32);

impl Core0Iram0ExceptionMonitor {
    pub const fn core_0_iram0_recording_addr(self) -> u32 { get(self.0, 0, 24) }
    pub const fn core_0_iram0_recording_wr(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn core_0_iram0_recording_loadstore(self) -> bool { get(self.0, 25, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0Dram0ExceptionMonitor0(pub u32);

impl Core0Dram0ExceptionMonitor0 {
    pub const fn core_0_dram0_recording_addr_0(self) -> u32 { get(self.0, 0, 24) }
    pub const fn core_0_dram0_recording_wr_0(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn core_0_dram0_recording_byteen_0(self) -> u32 { get(self.0, 25, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0Dram0ExceptionMonitor1(pub u32);

impl Core0Dram0ExceptionMonitor1 {
    pub const fn core_0_dram0_recording_pc_0(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0Dram0ExceptionMonitor2(pub u32);

impl Core0Dram0ExceptionMonitor2 {
    pub const fn core_0_dram0_recording_addr_1(self) -> u32 { get(self.0, 0, 24) }
    pub const fn core_0_dram0_recording_wr_1(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn core_0_dram0_recording_byteen_1(self) -> u32 { get(self.0, 25, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0Dram0ExceptionMonitor3(pub u32);

impl Core0Dram0ExceptionMonitor3 {
    pub const fn core_0_dram0_recording_pc_1(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreXIram0Dram0ExceptionMonitor(pub u32);

impl CoreXIram0Dram0ExceptionMonitor {
    pub const fn core_x_iram0_dram0_limit_cycle(self) -> u32 { get(self.0, 0, 20) }
    pub const fn set_core_x_iram0_dram0_limit_cycle(&mut self, value: u32) { set(&mut self.0, 0, 20, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0LastpcBeforeException(pub u32);

impl Core0LastpcBeforeException {
    pub const fn core_0_lastpc_before_exc(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0DebugMode(pub u32);

impl Core0DebugMode {
    pub const fn core_0_debug_mode(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn core_0_debug_module_active(self) -> bool { get(self.0, 1, 1) != 0 }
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
    pub const fn assist_debug_date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_assist_debug_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

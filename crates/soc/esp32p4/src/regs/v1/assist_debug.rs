/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/assist_debug_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct AssistDebug {
    address: usize,
}

impl AssistDebug {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn core_intr_ena(self, n: usize) -> Reg<CoreIntrEna, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x0 + n * 0x80) } }
    pub const fn core_intr_raw(self, n: usize) -> Reg<CoreIntrRaw, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x4 + n * 0x80) } }
    pub const fn core_intr_rls(self, n: usize) -> Reg<CoreIntrRls, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x8 + n * 0x80) } }
    pub const fn core_intr_clr(self, n: usize) -> Reg<CoreIntrClr, W> { assert!(n < 2); unsafe { Reg::new(self.address + 0xc + n * 0x80) } }
    pub const fn core_0_area_dram0_min(self, n: usize) -> Reg<Core0AreaDram0Min, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x10 + n * 0x8) } }
    pub const fn core_0_area_dram0_max(self, n: usize) -> Reg<Core0AreaDram0Max, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x14 + n * 0x8) } }
    pub const fn core_0_area_pif_min(self, n: usize) -> Reg<Core0AreaPifMin, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x20 + n * 0x8) } }
    pub const fn core_0_area_pif_max(self, n: usize) -> Reg<Core0AreaPifMax, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x24 + n * 0x8) } }
    pub const fn core_area_pc(self, n: usize) -> Reg<CoreAreaPc, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x30 + n * 0x80) } }
    pub const fn core_area_sp(self, n: usize) -> Reg<CoreAreaSp, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x34 + n * 0x80) } }
    pub const fn core_sp_min(self, n: usize) -> Reg<CoreSpMin, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x38 + n * 0x80) } }
    pub const fn core_sp_max(self, n: usize) -> Reg<CoreSpMax, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x3c + n * 0x80) } }
    pub const fn core_sp_pc(self, n: usize) -> Reg<CoreSpPc, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x40 + n * 0x80) } }
    pub const fn core_rcd_en(self, n: usize) -> Reg<CoreRcdEn, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x44 + n * 0x80) } }
    pub const fn core_rcd_pdebugpc(self, n: usize) -> Reg<CoreRcdPdebugpc, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x48 + n * 0x80) } }
    pub const fn core_rcd_pdebugsp(self, n: usize) -> Reg<CoreRcdPdebugsp, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x4c + n * 0x80) } }
    pub const fn core_0_iram0_exception_monitor(self, n: usize) -> Reg<Core0Iram0ExceptionMonitor, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x50 + n * 0x4) } }
    pub const fn core_dram0_exception_monitor_0(self, n: usize) -> Reg<CoreDram0ExceptionMonitor0, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x58 + n * 0x80) } }
    pub const fn core_dram0_exception_monitor_1(self, n: usize) -> Reg<CoreDram0ExceptionMonitor1, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x5c + n * 0x80) } }
    pub const fn core_dram0_exception_monitor_2(self, n: usize) -> Reg<CoreDram0ExceptionMonitor2, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x60 + n * 0x80) } }
    pub const fn core_dram0_exception_monitor_3(self, n: usize) -> Reg<CoreDram0ExceptionMonitor3, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x64 + n * 0x80) } }
    pub const fn core_dram0_exception_monitor_4(self, n: usize) -> Reg<CoreDram0ExceptionMonitor4, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x68 + n * 0x80) } }
    pub const fn core_dram0_exception_monitor_5(self, n: usize) -> Reg<CoreDram0ExceptionMonitor5, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x6c + n * 0x80) } }
    pub const fn core_lastpc_before_exception(self, n: usize) -> Reg<CoreLastpcBeforeException, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x70 + n * 0x80) } }
    pub const fn core_debug_mode(self, n: usize) -> Reg<CoreDebugMode, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x74 + n * 0x80) } }
    pub const fn core_1_area_dram0_min(self, n: usize) -> Reg<Core1AreaDram0Min, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x90 + n * 0x8) } }
    pub const fn core_1_area_dram0_max(self, n: usize) -> Reg<Core1AreaDram0Max, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x94 + n * 0x8) } }
    pub const fn core_1_area_pif_min(self, n: usize) -> Reg<Core1AreaPifMin, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xa0 + n * 0x8) } }
    pub const fn core_1_area_pif_max(self, n: usize) -> Reg<Core1AreaPifMax, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xa4 + n * 0x8) } }
    pub const fn core_1_iram0_exception_monitor(self, n: usize) -> Reg<Core1Iram0ExceptionMonitor, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0xd0 + n * 0x4) } }
    pub const fn core_x_iram0_dram0_exception_monitor(self, n: usize) -> Reg<CoreXIram0Dram0ExceptionMonitor, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x100 + n * 0x4) } }
    pub const fn clock_gate(self) -> Reg<ClockGate, RW> { unsafe { Reg::new(self.address + 0x108) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreIntrEna(pub u32);

impl CoreIntrEna {
    pub const fn core_area_dram0_0_rd_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_core_area_dram0_0_rd_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn core_area_dram0_0_wr_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_core_area_dram0_0_wr_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn core_area_dram0_1_rd_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_core_area_dram0_1_rd_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn core_area_dram0_1_wr_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_core_area_dram0_1_wr_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core_area_pif_0_rd_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core_area_pif_0_rd_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core_area_pif_0_wr_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core_area_pif_0_wr_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn core_area_pif_1_rd_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_core_area_pif_1_rd_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn core_area_pif_1_wr_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_core_area_pif_1_wr_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn core_sp_spill_min_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_core_sp_spill_min_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn core_sp_spill_max_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_core_sp_spill_max_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreIntrRaw(pub u32);

impl CoreIntrRaw {
    pub const fn core_area_dram0_0_rd_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn core_area_dram0_0_wr_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn core_area_dram0_1_rd_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn core_area_dram0_1_wr_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn core_area_pif_0_rd_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn core_area_pif_0_wr_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn core_area_pif_1_rd_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn core_area_pif_1_wr_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn core_sp_spill_min_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn core_sp_spill_max_raw(self) -> bool { get(self.0, 9, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreIntrRls(pub u32);

impl CoreIntrRls {
    pub const fn core_area_dram0_0_rd_rls(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_core_area_dram0_0_rd_rls(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn core_area_dram0_0_wr_rls(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_core_area_dram0_0_wr_rls(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn core_area_dram0_1_rd_rls(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_core_area_dram0_1_rd_rls(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn core_area_dram0_1_wr_rls(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_core_area_dram0_1_wr_rls(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core_area_pif_0_rd_rls(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core_area_pif_0_rd_rls(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core_area_pif_0_wr_rls(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core_area_pif_0_wr_rls(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn core_area_pif_1_rd_rls(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_core_area_pif_1_rd_rls(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn core_area_pif_1_wr_rls(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_core_area_pif_1_wr_rls(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn core_sp_spill_min_rls(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_core_sp_spill_min_rls(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn core_sp_spill_max_rls(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_core_sp_spill_max_rls(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreIntrClr(pub u32);

impl CoreIntrClr {
    pub const fn set_core_area_dram0_0_rd_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_core_area_dram0_0_wr_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_core_area_dram0_1_rd_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_core_area_dram0_1_wr_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_core_area_pif_0_rd_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_core_area_pif_0_wr_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_core_area_pif_1_rd_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_core_area_pif_1_wr_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_core_sp_spill_min_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_core_sp_spill_max_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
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
pub struct CoreAreaPc(pub u32);

impl CoreAreaPc {
    pub const fn core_area_pc(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreAreaSp(pub u32);

impl CoreAreaSp {
    pub const fn core_area_sp(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreSpMin(pub u32);

impl CoreSpMin {
    pub const fn core_sp_min(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_core_sp_min(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreSpMax(pub u32);

impl CoreSpMax {
    pub const fn core_sp_max(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_core_sp_max(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreSpPc(pub u32);

impl CoreSpPc {
    pub const fn core_sp_pc(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreRcdEn(pub u32);

impl CoreRcdEn {
    pub const fn core_rcd_recorden(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_core_rcd_recorden(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn core_rcd_pdebugen(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_core_rcd_pdebugen(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreRcdPdebugpc(pub u32);

impl CoreRcdPdebugpc {
    pub const fn core_rcd_pdebugpc(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreRcdPdebugsp(pub u32);

impl CoreRcdPdebugsp {
    pub const fn core_rcd_pdebugsp(self) -> u32 { get(self.0, 0, 32) }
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
pub struct CoreDram0ExceptionMonitor0(pub u32);

impl CoreDram0ExceptionMonitor0 {
    pub const fn core_dram0_recording_wr_0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn core_dram0_recording_byteen_0(self) -> u32 { get(self.0, 1, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreDram0ExceptionMonitor1(pub u32);

impl CoreDram0ExceptionMonitor1 {
    pub const fn core_dram0_recording_addr_0(self) -> u32 { get(self.0, 0, 24) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreDram0ExceptionMonitor2(pub u32);

impl CoreDram0ExceptionMonitor2 {
    pub const fn core_dram0_recording_pc_0(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreDram0ExceptionMonitor3(pub u32);

impl CoreDram0ExceptionMonitor3 {
    pub const fn core_dram0_recording_wr_1(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn core_dram0_recording_byteen_1(self) -> u32 { get(self.0, 1, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreDram0ExceptionMonitor4(pub u32);

impl CoreDram0ExceptionMonitor4 {
    pub const fn core_dram0_recording_addr_1(self) -> u32 { get(self.0, 0, 24) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreDram0ExceptionMonitor5(pub u32);

impl CoreDram0ExceptionMonitor5 {
    pub const fn core_dram0_recording_pc_1(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreLastpcBeforeException(pub u32);

impl CoreLastpcBeforeException {
    pub const fn core_lastpc_before_exc(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreDebugMode(pub u32);

impl CoreDebugMode {
    pub const fn core_debug_mode(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn core_debug_module_active(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core1AreaDram0Min(pub u32);

impl Core1AreaDram0Min {
    pub const fn core_1_area_dram0_min(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_core_1_area_dram0_min(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core1AreaDram0Max(pub u32);

impl Core1AreaDram0Max {
    pub const fn core_1_area_dram0_max(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_core_1_area_dram0_max(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core1AreaPifMin(pub u32);

impl Core1AreaPifMin {
    pub const fn core_1_area_pif_min(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_core_1_area_pif_min(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core1AreaPifMax(pub u32);

impl Core1AreaPifMax {
    pub const fn core_1_area_pif_max(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_core_1_area_pif_max(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core1Iram0ExceptionMonitor(pub u32);

impl Core1Iram0ExceptionMonitor {
    pub const fn core_1_iram0_recording_addr(self) -> u32 { get(self.0, 0, 24) }
    pub const fn core_1_iram0_recording_wr(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn core_1_iram0_recording_loadstore(self) -> bool { get(self.0, 25, 1) != 0 }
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

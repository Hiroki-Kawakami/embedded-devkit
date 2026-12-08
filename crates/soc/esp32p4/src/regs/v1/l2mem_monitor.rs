/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/l2mem_monitor_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct L2memMonitor {
    address: usize,
}

impl L2memMonitor {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn log_setting(self) -> Reg<LogSetting, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn log_setting1(self) -> Reg<LogSetting1, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn log_check_data(self) -> Reg<LogCheckData, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn log_data_mask(self) -> Reg<LogDataMask, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn log_min(self) -> Reg<LogMin, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn log_max(self) -> Reg<LogMax, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn log_mem_start(self) -> Reg<LogMemStart, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn log_mem_end(self) -> Reg<LogMemEnd, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn log_mem_current_addr(self) -> Reg<LogMemCurrentAddr, R> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn log_mem_addr_update(self) -> Reg<LogMemAddrUpdate, W> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn log_mem_full_flag(self) -> Reg<LogMemFullFlag, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn clock_gate(self) -> Reg<ClockGate, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LogSetting(pub u32);

impl LogSetting {
    pub const fn log_mode(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_log_mode(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn log_mem_loop_enable(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_log_mem_loop_enable(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn log_core_ena(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_log_core_ena(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn log_dma_0_ena(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_log_dma_0_ena(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn log_dma_1_ena(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_log_dma_1_ena(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LogSetting1(pub u32);

impl LogSetting1 {
    pub const fn log_dma_2_ena(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_log_dma_2_ena(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn log_dma_3_ena(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_log_dma_3_ena(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LogCheckData(pub u32);

impl LogCheckData {
    pub const fn log_check_data(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_log_check_data(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LogDataMask(pub u32);

impl LogDataMask {
    pub const fn log_data_mask(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_log_data_mask(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LogMin(pub u32);

impl LogMin {
    pub const fn log_min(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_log_min(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LogMax(pub u32);

impl LogMax {
    pub const fn log_max(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_log_max(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LogMemStart(pub u32);

impl LogMemStart {
    pub const fn log_mem_start(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_log_mem_start(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LogMemEnd(pub u32);

impl LogMemEnd {
    pub const fn log_mem_end(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_log_mem_end(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LogMemCurrentAddr(pub u32);

impl LogMemCurrentAddr {
    pub const fn log_mem_current_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LogMemAddrUpdate(pub u32);

impl LogMemAddrUpdate {
    pub const fn set_log_mem_addr_update(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LogMemFullFlag(pub u32);

impl LogMemFullFlag {
    pub const fn log_mem_full_flag(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clr_log_mem_full_flag(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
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

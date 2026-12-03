/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/intpri_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Intpri {
    address: usize,
}

impl Intpri {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn core0_cpu_int_enable(self) -> Reg<Core0CpuIntEnable, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn core0_cpu_int_type(self) -> Reg<Core0CpuIntType, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn core0_cpu_int_eip_status(self) -> Reg<Core0CpuIntEipStatus, R> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn core0_cpu_int_pri(self, n: usize) -> Reg<Core0CpuIntPri, RW> { assert!(n < 32); unsafe { Reg::new(self.address + 0xc + n * 0x4) } }
    pub const fn core0_cpu_int_thresh(self) -> Reg<Core0CpuIntThresh, RW> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn cpu_intr_from_cpu(self, n: usize) -> Reg<CpuIntrFromCpu, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x90 + n * 0x4) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn clock_gate(self) -> Reg<ClockGate, RW> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn core0_cpu_int_clear(self) -> Reg<Core0CpuIntClear, RW> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn rnd_eco(self) -> Reg<RndEco, RW> { unsafe { Reg::new(self.address + 0xac) } }
    pub const fn rnd_eco_low(self) -> Reg<RndEcoLow, W> { unsafe { Reg::new(self.address + 0xb0) } }
    pub const fn rnd_eco_high(self) -> Reg<RndEcoHigh, W> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0CpuIntEnable(pub u32);

impl Core0CpuIntEnable {
    pub const fn core0_cpu_int_enable(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_core0_cpu_int_enable(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0CpuIntType(pub u32);

impl Core0CpuIntType {
    pub const fn core0_cpu_int_type(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_core0_cpu_int_type(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0CpuIntEipStatus(pub u32);

impl Core0CpuIntEipStatus {
    pub const fn core0_cpu_int_eip_status(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0CpuIntPri(pub u32);

impl Core0CpuIntPri {
    pub const fn core0_cpu_pri_map(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_core0_cpu_pri_map(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0CpuIntThresh(pub u32);

impl Core0CpuIntThresh {
    pub const fn core0_cpu_int_thresh(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_core0_cpu_int_thresh(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CpuIntrFromCpu(pub u32);

impl CpuIntrFromCpu {
    pub const fn cpu_intr_from_cpu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cpu_intr_from_cpu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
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
pub struct ClockGate(pub u32);

impl ClockGate {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Core0CpuIntClear(pub u32);

impl Core0CpuIntClear {
    pub const fn core0_cpu_int_clear(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_core0_cpu_int_clear(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RndEco(pub u32);

impl RndEco {
    pub const fn set_redcy_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn redcy_result(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RndEcoLow(pub u32);

impl RndEcoLow {
    pub const fn set_redcy_low(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RndEcoHigh(pub u32);

impl RndEcoHigh {
    pub const fn set_redcy_high(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

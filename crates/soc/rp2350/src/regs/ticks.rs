/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Ticks {
    address: usize,
}

impl Ticks {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn proc_ctrl(self, n: usize) -> Reg<ProcCtrl, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x0 + n * 0xc) } }
    pub const fn proc_cycles(self, n: usize) -> Reg<ProcCycles, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x4 + n * 0xc) } }
    pub const fn proc_count(self, n: usize) -> Reg<ProcCount, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x8 + n * 0xc) } }
    pub const fn timer_ctrl(self, n: usize) -> Reg<TimerCtrl, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x18 + n * 0xc) } }
    pub const fn timer_cycles(self, n: usize) -> Reg<TimerCycles, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x1c + n * 0xc) } }
    pub const fn timer_count(self, n: usize) -> Reg<TimerCount, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x20 + n * 0xc) } }
    pub const fn watchdog_ctrl(self) -> Reg<WatchdogCtrl, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn watchdog_cycles(self) -> Reg<WatchdogCycles, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn watchdog_count(self) -> Reg<WatchdogCount, R> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn riscv_ctrl(self) -> Reg<RiscvCtrl, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn riscv_cycles(self) -> Reg<RiscvCycles, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn riscv_count(self) -> Reg<RiscvCount, R> { unsafe { Reg::new(self.address + 0x44) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcCtrl(pub u32);

impl ProcCtrl {
    pub const fn enable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_enable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn running(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcCycles(pub u32);

impl ProcCycles {
    pub const fn proc_cycles(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_proc_cycles(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcCount(pub u32);

impl ProcCount {
    pub const fn proc_count(self) -> u32 { get(self.0, 0, 9) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimerCtrl(pub u32);

impl TimerCtrl {
    pub const fn enable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_enable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn running(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimerCycles(pub u32);

impl TimerCycles {
    pub const fn timer_cycles(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_timer_cycles(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimerCount(pub u32);

impl TimerCount {
    pub const fn timer_count(self) -> u32 { get(self.0, 0, 9) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WatchdogCtrl(pub u32);

impl WatchdogCtrl {
    pub const fn enable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_enable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn running(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WatchdogCycles(pub u32);

impl WatchdogCycles {
    pub const fn watchdog_cycles(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_watchdog_cycles(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WatchdogCount(pub u32);

impl WatchdogCount {
    pub const fn watchdog_count(self) -> u32 { get(self.0, 0, 9) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RiscvCtrl(pub u32);

impl RiscvCtrl {
    pub const fn enable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_enable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn running(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RiscvCycles(pub u32);

impl RiscvCycles {
    pub const fn riscv_cycles(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_riscv_cycles(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RiscvCount(pub u32);

impl RiscvCount {
    pub const fn riscv_count(self) -> u32 { get(self.0, 0, 9) }
}

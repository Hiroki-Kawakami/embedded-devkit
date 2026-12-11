/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2040.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, W, get, set};

#[derive(Clone, Copy)]
pub struct Watchdog {
    address: usize,
}

impl Watchdog {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn ctrl(self) -> Reg<Ctrl, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn load(self) -> Reg<Load, W> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn reason(self) -> Reg<Reason, R> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn scratch(self, n: usize) -> Reg<u32, RW> { assert!(n < 8); unsafe { Reg::new(self.address + 0xc + n * 0x4) } }
    pub const fn tick(self) -> Reg<Tick, RW> { unsafe { Reg::new(self.address + 0x2c) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctrl(pub u32);

impl Ctrl {
    pub const fn time(self) -> u32 { get(self.0, 0, 24) }
    pub const fn pause_jtag(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_pause_jtag(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn pause_dbg0(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_pause_dbg0(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn pause_dbg1(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_pause_dbg1(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn enable(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_enable(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn trigger(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_trigger(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Load(pub u32);

impl Load {
    pub const fn set_load(&mut self, value: u32) { set(&mut self.0, 0, 24, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Reason(pub u32);

impl Reason {
    pub const fn timer(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn force(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Tick(pub u32);

impl Tick {
    pub const fn cycles(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_cycles(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn enable(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_enable(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn running(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn count(self) -> u32 { get(self.0, 11, 9) }
}

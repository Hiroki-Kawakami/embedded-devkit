/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Xosc {
    address: usize,
}

impl Xosc {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn ctrl(self) -> Reg<Ctrl, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn status(self) -> Reg<Status, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn dormant(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn startup(self) -> Reg<Startup, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn count(self) -> Reg<Count, RW> { unsafe { Reg::new(self.address + 0x10) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctrl(pub u32);

impl Ctrl {
    pub const fn freq_range(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_freq_range(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn enable(self) -> u32 { get(self.0, 12, 12) }
    pub const fn set_enable(&mut self, value: u32) { set(&mut self.0, 12, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status(pub u32);

impl Status {
    pub const fn freq_range(self) -> u32 { get(self.0, 0, 2) }
    pub const fn enabled(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn badwrite(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_badwrite(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn stable(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Startup(pub u32);

impl Startup {
    pub const fn delay(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_delay(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
    pub const fn x4(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_x4(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Count(pub u32);

impl Count {
    pub const fn count(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_count(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

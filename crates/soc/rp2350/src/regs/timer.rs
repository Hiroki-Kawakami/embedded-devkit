/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, W, get, set};

#[derive(Clone, Copy)]
pub struct Timer {
    address: usize,
}

impl Timer {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn timehw(self) -> Reg<u32, W> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn timelw(self) -> Reg<u32, W> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn timehr(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn timelr(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn alarm(self, n: usize) -> Reg<u32, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x10 + n * 0x4) } }
    pub const fn armed(self) -> Reg<Armed, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn timerawh(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn timerawl(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn dbgpause(self) -> Reg<Dbgpause, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn pause(self) -> Reg<Pause, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn locked(self) -> Reg<Locked, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn source(self) -> Reg<Source, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn intr(self) -> Reg<Intr, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn inte(self) -> Reg<Inte, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn intf(self) -> Reg<Intf, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn ints(self) -> Reg<Ints, R> { unsafe { Reg::new(self.address + 0x48) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Armed(pub u32);

impl Armed {
    pub const fn armed(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_armed(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dbgpause(pub u32);

impl Dbgpause {
    pub const fn dbg0(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_dbg0(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn dbg1(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_dbg1(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pause(pub u32);

impl Pause {
    pub const fn pause(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_pause(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Locked(pub u32);

impl Locked {
    pub const fn locked(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_locked(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Source(pub u32);

impl Source {
    pub const fn clk_sys(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_sys(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr(pub u32);

impl Intr {
    pub const fn alarm_0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_alarm_0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn alarm_1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_alarm_1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn alarm_2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_alarm_2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn alarm_3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_alarm_3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Inte(pub u32);

impl Inte {
    pub const fn alarm_0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_alarm_0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn alarm_1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_alarm_1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn alarm_2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_alarm_2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn alarm_3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_alarm_3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intf(pub u32);

impl Intf {
    pub const fn alarm_0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_alarm_0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn alarm_1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_alarm_1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn alarm_2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_alarm_2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn alarm_3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_alarm_3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ints(pub u32);

impl Ints {
    pub const fn alarm_0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn alarm_1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn alarm_2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn alarm_3(self) -> bool { get(self.0, 3, 1) != 0 }
}

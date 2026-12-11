/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Rosc {
    address: usize,
}

impl Rosc {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn ctrl(self) -> Reg<Ctrl, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn freqa(self) -> Reg<Freqa, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn freqb(self) -> Reg<Freqb, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn random(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn dormant(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn div(self) -> Reg<Div, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn phase(self) -> Reg<Phase, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn status(self) -> Reg<Status, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn randombit(self) -> Reg<Randombit, R> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn count(self) -> Reg<Count, RW> { unsafe { Reg::new(self.address + 0x24) } }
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
pub struct Freqa(pub u32);

impl Freqa {
    pub const fn ds0(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_ds0(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn ds0_random(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ds0_random(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ds1(self) -> u32 { get(self.0, 4, 3) }
    pub const fn set_ds1(&mut self, value: u32) { set(&mut self.0, 4, 3, value) }
    pub const fn ds1_random(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ds1_random(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ds2(self) -> u32 { get(self.0, 8, 3) }
    pub const fn set_ds2(&mut self, value: u32) { set(&mut self.0, 8, 3, value) }
    pub const fn ds3(self) -> u32 { get(self.0, 12, 3) }
    pub const fn set_ds3(&mut self, value: u32) { set(&mut self.0, 12, 3, value) }
    pub const fn passwd(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_passwd(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Freqb(pub u32);

impl Freqb {
    pub const fn ds4(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_ds4(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn ds5(self) -> u32 { get(self.0, 4, 3) }
    pub const fn set_ds5(&mut self, value: u32) { set(&mut self.0, 4, 3, value) }
    pub const fn ds6(self) -> u32 { get(self.0, 8, 3) }
    pub const fn set_ds6(&mut self, value: u32) { set(&mut self.0, 8, 3, value) }
    pub const fn ds7(self) -> u32 { get(self.0, 12, 3) }
    pub const fn set_ds7(&mut self, value: u32) { set(&mut self.0, 12, 3, value) }
    pub const fn passwd(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_passwd(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Div(pub u32);

impl Div {
    pub const fn div(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_div(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Phase(pub u32);

impl Phase {
    pub const fn shift(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_shift(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn flip(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_flip(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn enable(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_enable(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn passwd(self) -> u32 { get(self.0, 4, 8) }
    pub const fn set_passwd(&mut self, value: u32) { set(&mut self.0, 4, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status(pub u32);

impl Status {
    pub const fn enabled(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn div_running(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn badwrite(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_badwrite(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn stable(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Randombit(pub u32);

impl Randombit {
    pub const fn randombit(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Count(pub u32);

impl Count {
    pub const fn count(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_count(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

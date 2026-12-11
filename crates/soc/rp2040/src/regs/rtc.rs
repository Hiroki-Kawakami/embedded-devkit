/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2040.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Rtc {
    address: usize,
}

impl Rtc {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn clkdiv_m1(self) -> Reg<ClkdivM1, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn setup_0(self) -> Reg<Setup0, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn setup_1(self) -> Reg<Setup1, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn ctrl(self) -> Reg<Ctrl, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn irq_setup_0(self) -> Reg<IrqSetup0, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn irq_setup_1(self) -> Reg<IrqSetup1, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn rtc_1(self) -> Reg<Rtc1, R> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn rtc_0(self) -> Reg<Rtc0, R> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn intr(self) -> Reg<Intr, R> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn inte(self) -> Reg<Inte, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn intf(self) -> Reg<Intf, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn ints(self) -> Reg<Ints, R> { unsafe { Reg::new(self.address + 0x2c) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkdivM1(pub u32);

impl ClkdivM1 {
    pub const fn clkdiv_m1(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_clkdiv_m1(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Setup0(pub u32);

impl Setup0 {
    pub const fn day(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_day(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn month(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_month(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn year(self) -> u32 { get(self.0, 12, 12) }
    pub const fn set_year(&mut self, value: u32) { set(&mut self.0, 12, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Setup1(pub u32);

impl Setup1 {
    pub const fn sec(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_sec(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn min(self) -> u32 { get(self.0, 8, 6) }
    pub const fn set_min(&mut self, value: u32) { set(&mut self.0, 8, 6, value) }
    pub const fn hour(self) -> u32 { get(self.0, 16, 5) }
    pub const fn set_hour(&mut self, value: u32) { set(&mut self.0, 16, 5, value) }
    pub const fn dotw(self) -> u32 { get(self.0, 24, 3) }
    pub const fn set_dotw(&mut self, value: u32) { set(&mut self.0, 24, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctrl(pub u32);

impl Ctrl {
    pub const fn rtc_enable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rtc_enable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rtc_active(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn load(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_load(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn force_notleapyear(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_force_notleapyear(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqSetup0(pub u32);

impl IrqSetup0 {
    pub const fn day(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_day(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn month(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_month(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn year(self) -> u32 { get(self.0, 12, 12) }
    pub const fn set_year(&mut self, value: u32) { set(&mut self.0, 12, 12, value) }
    pub const fn day_ena(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_day_ena(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn month_ena(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_month_ena(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn year_ena(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_year_ena(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn match_ena(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_match_ena(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn match_active(self) -> bool { get(self.0, 29, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqSetup1(pub u32);

impl IrqSetup1 {
    pub const fn sec(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_sec(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn min(self) -> u32 { get(self.0, 8, 6) }
    pub const fn set_min(&mut self, value: u32) { set(&mut self.0, 8, 6, value) }
    pub const fn hour(self) -> u32 { get(self.0, 16, 5) }
    pub const fn set_hour(&mut self, value: u32) { set(&mut self.0, 16, 5, value) }
    pub const fn dotw(self) -> u32 { get(self.0, 24, 3) }
    pub const fn set_dotw(&mut self, value: u32) { set(&mut self.0, 24, 3, value) }
    pub const fn sec_ena(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_sec_ena(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn min_ena(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_min_ena(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn hour_ena(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_hour_ena(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn dotw_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_dotw_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Rtc1(pub u32);

impl Rtc1 {
    pub const fn day(self) -> u32 { get(self.0, 0, 5) }
    pub const fn month(self) -> u32 { get(self.0, 8, 4) }
    pub const fn year(self) -> u32 { get(self.0, 12, 12) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Rtc0(pub u32);

impl Rtc0 {
    pub const fn sec(self) -> u32 { get(self.0, 0, 6) }
    pub const fn min(self) -> u32 { get(self.0, 8, 6) }
    pub const fn hour(self) -> u32 { get(self.0, 16, 5) }
    pub const fn dotw(self) -> u32 { get(self.0, 24, 3) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr(pub u32);

impl Intr {
    pub const fn rtc(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Inte(pub u32);

impl Inte {
    pub const fn rtc(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rtc(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intf(pub u32);

impl Intf {
    pub const fn rtc(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rtc(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ints(pub u32);

impl Ints {
    pub const fn rtc(self) -> bool { get(self.0, 0, 1) != 0 }
}

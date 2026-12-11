/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Adc {
    address: usize,
}

impl Adc {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn cs(self) -> Reg<Cs, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn result(self) -> Reg<Result, R> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn fcs(self) -> Reg<Fcs, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn fifo(self) -> Reg<Fifo, R> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn div(self) -> Reg<Div, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn intr(self) -> Reg<Intr, R> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn inte(self) -> Reg<Inte, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn intf(self) -> Reg<Intf, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn ints(self) -> Reg<Ints, R> { unsafe { Reg::new(self.address + 0x20) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cs(pub u32);

impl Cs {
    pub const fn en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ts_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ts_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn start_once(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_start_once(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn start_many(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_start_many(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ready(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn err(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn err_sticky(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_err_sticky(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ainsel(self) -> u32 { get(self.0, 12, 4) }
    pub const fn set_ainsel(&mut self, value: u32) { set(&mut self.0, 12, 4, value) }
    pub const fn rrobin(self) -> u32 { get(self.0, 16, 9) }
    pub const fn set_rrobin(&mut self, value: u32) { set(&mut self.0, 16, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Result(pub u32);

impl Result {
    pub const fn result(self) -> u32 { get(self.0, 0, 12) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Fcs(pub u32);

impl Fcs {
    pub const fn en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn shift(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_shift(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn err(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_err(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn dreq_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_dreq_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn empty(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn full(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn under(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_under(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn over(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_over(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn level(self) -> u32 { get(self.0, 16, 4) }
    pub const fn thresh(self) -> u32 { get(self.0, 24, 4) }
    pub const fn set_thresh(&mut self, value: u32) { set(&mut self.0, 24, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Fifo(pub u32);

impl Fifo {
    pub const fn val(self) -> u32 { get(self.0, 0, 12) }
    pub const fn err(self) -> bool { get(self.0, 15, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Div(pub u32);

impl Div {
    pub const fn frac(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_frac(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn int(self) -> u32 { get(self.0, 8, 16) }
    pub const fn set_int(&mut self, value: u32) { set(&mut self.0, 8, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr(pub u32);

impl Intr {
    pub const fn fifo(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Inte(pub u32);

impl Inte {
    pub const fn fifo(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_fifo(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intf(pub u32);

impl Intf {
    pub const fn fifo(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_fifo(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ints(pub u32);

impl Ints {
    pub const fn fifo(self) -> bool { get(self.0, 0, 1) != 0 }
}

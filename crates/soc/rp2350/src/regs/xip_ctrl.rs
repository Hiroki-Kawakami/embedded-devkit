/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct XipCtrl {
    address: usize,
}

impl XipCtrl {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn ctrl(self) -> Reg<Ctrl, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn stat(self) -> Reg<Stat, R> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn ctr_hit(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn ctr_acc(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn stream_addr(self) -> Reg<StreamAddr, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn stream_ctr(self) -> Reg<StreamCtr, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn stream_fifo(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x1c) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctrl(pub u32);

impl Ctrl {
    pub const fn en_secure(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_en_secure(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn en_nonsecure(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_en_nonsecure(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn power_down(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_power_down(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn no_uncached_sec(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_no_uncached_sec(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn no_uncached_nonsec(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_no_uncached_nonsec(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn no_untranslated_sec(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_no_untranslated_sec(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn no_untranslated_nonsec(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_no_untranslated_nonsec(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn maint_nonsec(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_maint_nonsec(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn split_ways(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_split_ways(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn writable_m0(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_writable_m0(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn writable_m1(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_writable_m1(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Stat(pub u32);

impl Stat {
    pub const fn fifo_empty(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn fifo_full(self) -> bool { get(self.0, 2, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct StreamAddr(pub u32);

impl StreamAddr {
    pub const fn stream_addr(self) -> u32 { get(self.0, 2, 30) }
    pub const fn set_stream_addr(&mut self, value: u32) { set(&mut self.0, 2, 30, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct StreamCtr(pub u32);

impl StreamCtr {
    pub const fn stream_ctr(self) -> u32 { get(self.0, 0, 22) }
    pub const fn set_stream_ctr(&mut self, value: u32) { set(&mut self.0, 0, 22, value) }
}

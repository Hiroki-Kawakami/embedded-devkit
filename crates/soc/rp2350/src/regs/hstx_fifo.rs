/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{RW, Reg, W, get, set};

#[derive(Clone, Copy)]
pub struct HstxFifo {
    address: usize,
}

impl HstxFifo {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn stat(self) -> Reg<Stat, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn fifo(self) -> Reg<u32, W> { unsafe { Reg::new(self.address + 0x4) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Stat(pub u32);

impl Stat {
    pub const fn level(self) -> u32 { get(self.0, 0, 8) }
    pub const fn full(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn empty(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn wof(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_wof(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

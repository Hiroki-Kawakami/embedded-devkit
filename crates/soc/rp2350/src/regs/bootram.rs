/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Bootram {
    address: usize,
}

impl Bootram {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn write_once(self, n: usize) -> Reg<u32, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x800 + n * 0x4) } }
    pub const fn bootlock_stat(self) -> Reg<BootlockStat, RW> { unsafe { Reg::new(self.address + 0x808) } }
    pub const fn bootlock(self, n: usize) -> Reg<u32, RW> { assert!(n < 8); unsafe { Reg::new(self.address + 0x80c + n * 0x4) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BootlockStat(pub u32);

impl BootlockStat {
    pub const fn bootlock_stat(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_bootlock_stat(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

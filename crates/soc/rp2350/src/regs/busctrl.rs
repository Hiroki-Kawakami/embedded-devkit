/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Busctrl {
    address: usize,
}

impl Busctrl {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn bus_priority(self) -> Reg<BusPriority, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn bus_priority_ack(self) -> Reg<BusPriorityAck, R> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn perfctr_en(self) -> Reg<PerfctrEn, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn perfctr(self, n: usize) -> Reg<Perfctr, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0xc + n * 0x8) } }
    pub const fn perfsel(self, n: usize) -> Reg<Perfsel, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x10 + n * 0x8) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BusPriority(pub u32);

impl BusPriority {
    pub const fn proc0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_proc0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn proc1(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_proc1(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn dma_r(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_dma_r(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn dma_w(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_dma_w(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BusPriorityAck(pub u32);

impl BusPriorityAck {
    pub const fn bus_priority_ack(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PerfctrEn(pub u32);

impl PerfctrEn {
    pub const fn perfctr_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_perfctr_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Perfctr(pub u32);

impl Perfctr {
    pub const fn perfctr(self) -> u32 { get(self.0, 0, 24) }
    pub const fn set_perfctr(&mut self, value: u32) { set(&mut self.0, 0, 24, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Perfsel(pub u32);

impl Perfsel {
    pub const fn perfsel(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_perfsel(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
}

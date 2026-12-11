/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, W, get, set};

#[derive(Clone, Copy)]
pub struct Sha256 {
    address: usize,
}

impl Sha256 {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn csr(self) -> Reg<Csr, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn wdata(self) -> Reg<u32, W> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn sum(self, n: usize) -> Reg<u32, R> { assert!(n < 8); unsafe { Reg::new(self.address + 0x8 + n * 0x4) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Csr(pub u32);

impl Csr {
    pub const fn start(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_start(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn wdata_rdy(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn sum_vld(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn err_wdata_not_rdy(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_err_wdata_not_rdy(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn dma_size(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_dma_size(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn bswap(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_bswap(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

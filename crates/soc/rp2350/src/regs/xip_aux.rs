/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, Reg, W, get, set};

#[derive(Clone, Copy)]
pub struct XipAux {
    address: usize,
}

impl XipAux {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn stream(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn qmi_direct_tx(self) -> Reg<QmiDirectTx, W> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn qmi_direct_rx(self) -> Reg<QmiDirectRx, R> { unsafe { Reg::new(self.address + 0x8) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct QmiDirectTx(pub u32);

impl QmiDirectTx {
    pub const fn set_data(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn set_iwidth(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn set_dwidth(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_oe(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_nopush(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct QmiDirectRx(pub u32);

impl QmiDirectRx {
    pub const fn qmi_direct_rx(self) -> u32 { get(self.0, 0, 16) }
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct CoresightTrace {
    address: usize,
}

impl CoresightTrace {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn ctrl_status(self) -> Reg<CtrlStatus, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn trace_capture_fifo(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x4) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CtrlStatus(pub u32);

impl CtrlStatus {
    pub const fn trace_capture_fifo_flush(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_trace_capture_fifo_flush(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn trace_capture_fifo_overflow(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_trace_capture_fifo_overflow(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

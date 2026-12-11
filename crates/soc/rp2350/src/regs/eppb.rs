/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Eppb {
    address: usize,
}

impl Eppb {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn nmi_mask0(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn nmi_mask1(self) -> Reg<NmiMask1, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn sleepctrl(self) -> Reg<Sleepctrl, RW> { unsafe { Reg::new(self.address + 0x8) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct NmiMask1(pub u32);

impl NmiMask1 {
    pub const fn nmi_mask1(self) -> u32 { get(self.0, 0, 20) }
    pub const fn set_nmi_mask1(&mut self, value: u32) { set(&mut self.0, 0, 20, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Sleepctrl(pub u32);

impl Sleepctrl {
    pub const fn light_sleep(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_light_sleep(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn wicenreq(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_wicenreq(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn wicenack(self) -> bool { get(self.0, 2, 1) != 0 }
}

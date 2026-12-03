/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/hardware_lock_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct HardwareLock {
    address: usize,
}

impl HardwareLock {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn addr_lock(self) -> Reg<AddrLock, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn lr_addr(self) -> Reg<LrAddr, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn lr_value(self) -> Reg<LrValue, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn lock_status(self) -> Reg<LockStatus, R> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn counter(self) -> Reg<Counter, RW> { unsafe { Reg::new(self.address + 0x10) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AddrLock(pub u32);

impl AddrLock {
    pub const fn lock(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_lock(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LrAddr(pub u32);

impl LrAddr {
    pub const fn gloable_lr_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_gloable_lr_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LrValue(pub u32);

impl LrValue {
    pub const fn gloable_lr_value(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_gloable_lr_value(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LockStatus(pub u32);

impl LockStatus {
    pub const fn lock_status(self) -> u32 { get(self.0, 0, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Counter(pub u32);

impl Counter {
    pub const fn wait_counter(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_wait_counter(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

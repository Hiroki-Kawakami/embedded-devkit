/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct PadsQspi {
    address: usize,
}

impl PadsQspi {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn voltage_select(self) -> Reg<VoltageSelect, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn gpio_qspi_sclk(self) -> Reg<GpioQspiSclk, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn gpio_qspi_sd(self, n: usize) -> Reg<GpioQspiSd, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x8 + n * 0x4) } }
    pub const fn gpio_qspi_ss(self) -> Reg<GpioQspiSs, RW> { unsafe { Reg::new(self.address + 0x18) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VoltageSelect(pub u32);

impl VoltageSelect {
    pub const fn voltage_select(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_voltage_select(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioQspiSclk(pub u32);

impl GpioQspiSclk {
    pub const fn slewfast(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slewfast(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn schmitt(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_schmitt(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn pde(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_pde(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn pue(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_pue(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn drive(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_drive(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn ie(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ie(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn od(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_od(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn iso(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_iso(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioQspiSd(pub u32);

impl GpioQspiSd {
    pub const fn slewfast(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slewfast(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn schmitt(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_schmitt(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn pde(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_pde(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn pue(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_pue(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn drive(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_drive(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn ie(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ie(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn od(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_od(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn iso(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_iso(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioQspiSs(pub u32);

impl GpioQspiSs {
    pub const fn slewfast(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slewfast(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn schmitt(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_schmitt(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn pde(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_pde(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn pue(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_pue(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn drive(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_drive(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn ie(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ie(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn od(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_od(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn iso(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_iso(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

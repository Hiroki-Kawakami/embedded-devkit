/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Syscfg {
    address: usize,
}

impl Syscfg {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn proc_config(self) -> Reg<ProcConfig, R> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn proc_in_sync_bypass(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn proc_in_sync_bypass_hi(self) -> Reg<ProcInSyncBypassHi, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn dbgforce(self) -> Reg<Dbgforce, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn mempowerdown(self) -> Reg<Mempowerdown, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn auxctrl(self) -> Reg<Auxctrl, RW> { unsafe { Reg::new(self.address + 0x14) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcConfig(pub u32);

impl ProcConfig {
    pub const fn proc0_halted(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn proc1_halted(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcInSyncBypassHi(pub u32);

impl ProcInSyncBypassHi {
    pub const fn gpio(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_gpio(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn usb_dp(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_usb_dp(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn usb_dm(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_usb_dm(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn qspi_sck(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_qspi_sck(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn qspi_csn(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_qspi_csn(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn qspi_sd(self) -> u32 { get(self.0, 28, 4) }
    pub const fn set_qspi_sd(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dbgforce(pub u32);

impl Dbgforce {
    pub const fn swdo(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn swdi(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_swdi(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn swclk(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_swclk(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn attach(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_attach(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Mempowerdown(pub u32);

impl Mempowerdown {
    pub const fn sram0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_sram0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn sram1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sram1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn sram2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_sram2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sram3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sram3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn sram4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_sram4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn sram5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_sram5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn sram6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_sram6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sram7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sram7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn sram8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_sram8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn sram9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_sram9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn usb(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_usb(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn rom(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_rom(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn bootram(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_bootram(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Auxctrl(pub u32);

impl Auxctrl {
    pub const fn auxctrl(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_auxctrl(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

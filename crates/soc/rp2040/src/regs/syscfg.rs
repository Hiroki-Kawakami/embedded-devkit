/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2040.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Syscfg {
    address: usize,
}

impl Syscfg {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn proc_nmi_mask(self, n: usize) -> Reg<u32, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x0 + n * 0x4) } }
    pub const fn proc_config(self) -> Reg<ProcConfig, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn proc_in_sync_bypass(self) -> Reg<ProcInSyncBypass, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn proc_in_sync_bypass_hi(self) -> Reg<ProcInSyncBypassHi, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn dbgforce(self) -> Reg<Dbgforce, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn mempowerdown(self) -> Reg<Mempowerdown, RW> { unsafe { Reg::new(self.address + 0x18) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcConfig(pub u32);

impl ProcConfig {
    pub const fn proc0_halted(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn proc1_halted(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn proc0_dap_instid(self) -> u32 { get(self.0, 24, 4) }
    pub const fn set_proc0_dap_instid(&mut self, value: u32) { set(&mut self.0, 24, 4, value) }
    pub const fn proc1_dap_instid(self) -> u32 { get(self.0, 28, 4) }
    pub const fn set_proc1_dap_instid(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcInSyncBypass(pub u32);

impl ProcInSyncBypass {
    pub const fn proc_in_sync_bypass(self) -> u32 { get(self.0, 0, 30) }
    pub const fn set_proc_in_sync_bypass(&mut self, value: u32) { set(&mut self.0, 0, 30, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcInSyncBypassHi(pub u32);

impl ProcInSyncBypassHi {
    pub const fn proc_in_sync_bypass_hi(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_proc_in_sync_bypass_hi(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dbgforce(pub u32);

impl Dbgforce {
    pub const fn proc0_swdo(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn proc0_swdi(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_proc0_swdi(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn proc0_swclk(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_proc0_swclk(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn proc0_attach(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_proc0_attach(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn proc1_swdo(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn proc1_swdi(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_proc1_swdi(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn proc1_swclk(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_proc1_swclk(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn proc1_attach(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_proc1_attach(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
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
    pub const fn usb(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_usb(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn rom(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_rom(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

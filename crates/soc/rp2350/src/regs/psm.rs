/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Psm {
    address: usize,
}

impl Psm {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn frce_on(self) -> Reg<FrceOn, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn frce_off(self) -> Reg<FrceOff, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn wdsel(self) -> Reg<Wdsel, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn done(self) -> Reg<Done, R> { unsafe { Reg::new(self.address + 0xc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FrceOn(pub u32);

impl FrceOn {
    pub const fn proc_cold(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_proc_cold(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn otp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_otp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rosc(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rosc(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn xosc(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_xosc(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn resets(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_resets(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn clocks(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_clocks(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn psm_ready(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_psm_ready(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn busfabric(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_busfabric(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn rom(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_rom(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn bootram(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_bootram(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn sram0(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_sram0(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn sram1(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_sram1(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn sram2(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_sram2(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn sram3(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_sram3(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn sram4(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_sram4(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn sram5(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_sram5(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn sram6(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_sram6(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn sram7(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_sram7(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn sram8(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_sram8(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn sram9(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_sram9(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn xip(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_xip(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn sio(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_sio(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn accessctrl(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_accessctrl(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn proc0(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_proc0(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn proc1(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_proc1(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FrceOff(pub u32);

impl FrceOff {
    pub const fn proc_cold(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_proc_cold(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn otp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_otp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rosc(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rosc(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn xosc(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_xosc(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn resets(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_resets(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn clocks(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_clocks(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn psm_ready(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_psm_ready(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn busfabric(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_busfabric(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn rom(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_rom(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn bootram(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_bootram(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn sram0(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_sram0(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn sram1(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_sram1(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn sram2(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_sram2(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn sram3(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_sram3(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn sram4(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_sram4(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn sram5(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_sram5(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn sram6(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_sram6(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn sram7(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_sram7(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn sram8(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_sram8(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn sram9(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_sram9(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn xip(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_xip(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn sio(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_sio(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn accessctrl(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_accessctrl(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn proc0(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_proc0(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn proc1(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_proc1(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Wdsel(pub u32);

impl Wdsel {
    pub const fn proc_cold(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_proc_cold(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn otp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_otp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rosc(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rosc(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn xosc(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_xosc(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn resets(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_resets(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn clocks(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_clocks(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn psm_ready(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_psm_ready(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn busfabric(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_busfabric(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn rom(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_rom(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn bootram(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_bootram(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn sram0(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_sram0(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn sram1(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_sram1(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn sram2(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_sram2(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn sram3(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_sram3(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn sram4(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_sram4(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn sram5(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_sram5(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn sram6(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_sram6(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn sram7(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_sram7(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn sram8(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_sram8(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn sram9(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_sram9(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn xip(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_xip(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn sio(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_sio(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn accessctrl(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_accessctrl(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn proc0(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_proc0(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn proc1(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_proc1(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Done(pub u32);

impl Done {
    pub const fn proc_cold(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn otp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn rosc(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn xosc(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn resets(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn clocks(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn psm_ready(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn busfabric(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn rom(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn bootram(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn sram0(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn sram1(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn sram2(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn sram3(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn sram4(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn sram5(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn sram6(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn sram7(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn sram8(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn sram9(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn xip(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn sio(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn accessctrl(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn proc0(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn proc1(self) -> bool { get(self.0, 24, 1) != 0 }
}

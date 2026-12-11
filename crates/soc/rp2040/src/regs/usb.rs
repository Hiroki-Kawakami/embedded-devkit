/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2040.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, W, get, set};

#[derive(Clone, Copy)]
pub struct Usb {
    address: usize,
}

impl Usb {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn addr_endp(self) -> Reg<AddrEndp, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn addr_endp1(self) -> Reg<AddrEndp1, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn addr_endp2(self) -> Reg<AddrEndp2, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn addr_endp3(self) -> Reg<AddrEndp3, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn addr_endp4(self) -> Reg<AddrEndp4, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn addr_endp5(self) -> Reg<AddrEndp5, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn addr_endp6(self) -> Reg<AddrEndp6, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn addr_endp7(self) -> Reg<AddrEndp7, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn addr_endp8(self) -> Reg<AddrEndp8, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn addr_endp9(self) -> Reg<AddrEndp9, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn addr_endp10(self) -> Reg<AddrEndp10, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn addr_endp11(self) -> Reg<AddrEndp11, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn addr_endp12(self) -> Reg<AddrEndp12, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn addr_endp13(self) -> Reg<AddrEndp13, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn addr_endp14(self) -> Reg<AddrEndp14, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn addr_endp15(self) -> Reg<AddrEndp15, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn main_ctrl(self) -> Reg<MainCtrl, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn sof_wr(self) -> Reg<SofWr, W> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn sof_rd(self) -> Reg<SofRd, R> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn sie_ctrl(self) -> Reg<SieCtrl, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn sie_status(self) -> Reg<SieStatus, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn int_ep_ctrl(self) -> Reg<IntEpCtrl, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn buff_status(self) -> Reg<BuffStatus, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn buff_cpu_should_handle(self) -> Reg<BuffCpuShouldHandle, R> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn ep_abort(self) -> Reg<EpAbort, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn ep_abort_done(self) -> Reg<EpAbortDone, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn ep_stall_arm(self) -> Reg<EpStallArm, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn nak_poll(self) -> Reg<NakPoll, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn ep_status_stall_nak(self) -> Reg<EpStatusStallNak, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn usb_muxing(self) -> Reg<UsbMuxing, RW> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn usb_pwr(self) -> Reg<UsbPwr, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn usbphy_direct(self) -> Reg<UsbphyDirect, RW> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn usbphy_direct_override(self) -> Reg<UsbphyDirectOverride, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn usbphy_trim(self) -> Reg<UsbphyTrim, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn intr(self) -> Reg<Intr, R> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn inte(self) -> Reg<Inte, RW> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn intf(self) -> Reg<Intf, RW> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn ints(self) -> Reg<Ints, R> { unsafe { Reg::new(self.address + 0x98) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AddrEndp(pub u32);

impl AddrEndp {
    pub const fn address(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_address(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn endpoint(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_endpoint(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AddrEndp1(pub u32);

impl AddrEndp1 {
    pub const fn address(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_address(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn endpoint(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_endpoint(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn intep_dir(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_intep_dir(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn intep_preamble(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_intep_preamble(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AddrEndp2(pub u32);

impl AddrEndp2 {
    pub const fn address(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_address(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn endpoint(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_endpoint(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn intep_dir(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_intep_dir(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn intep_preamble(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_intep_preamble(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AddrEndp3(pub u32);

impl AddrEndp3 {
    pub const fn address(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_address(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn endpoint(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_endpoint(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn intep_dir(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_intep_dir(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn intep_preamble(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_intep_preamble(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AddrEndp4(pub u32);

impl AddrEndp4 {
    pub const fn address(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_address(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn endpoint(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_endpoint(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn intep_dir(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_intep_dir(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn intep_preamble(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_intep_preamble(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AddrEndp5(pub u32);

impl AddrEndp5 {
    pub const fn address(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_address(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn endpoint(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_endpoint(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn intep_dir(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_intep_dir(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn intep_preamble(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_intep_preamble(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AddrEndp6(pub u32);

impl AddrEndp6 {
    pub const fn address(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_address(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn endpoint(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_endpoint(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn intep_dir(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_intep_dir(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn intep_preamble(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_intep_preamble(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AddrEndp7(pub u32);

impl AddrEndp7 {
    pub const fn address(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_address(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn endpoint(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_endpoint(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn intep_dir(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_intep_dir(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn intep_preamble(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_intep_preamble(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AddrEndp8(pub u32);

impl AddrEndp8 {
    pub const fn address(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_address(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn endpoint(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_endpoint(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn intep_dir(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_intep_dir(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn intep_preamble(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_intep_preamble(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AddrEndp9(pub u32);

impl AddrEndp9 {
    pub const fn address(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_address(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn endpoint(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_endpoint(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn intep_dir(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_intep_dir(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn intep_preamble(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_intep_preamble(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AddrEndp10(pub u32);

impl AddrEndp10 {
    pub const fn address(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_address(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn endpoint(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_endpoint(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn intep_dir(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_intep_dir(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn intep_preamble(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_intep_preamble(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AddrEndp11(pub u32);

impl AddrEndp11 {
    pub const fn address(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_address(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn endpoint(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_endpoint(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn intep_dir(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_intep_dir(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn intep_preamble(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_intep_preamble(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AddrEndp12(pub u32);

impl AddrEndp12 {
    pub const fn address(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_address(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn endpoint(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_endpoint(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn intep_dir(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_intep_dir(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn intep_preamble(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_intep_preamble(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AddrEndp13(pub u32);

impl AddrEndp13 {
    pub const fn address(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_address(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn endpoint(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_endpoint(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn intep_dir(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_intep_dir(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn intep_preamble(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_intep_preamble(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AddrEndp14(pub u32);

impl AddrEndp14 {
    pub const fn address(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_address(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn endpoint(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_endpoint(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn intep_dir(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_intep_dir(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn intep_preamble(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_intep_preamble(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AddrEndp15(pub u32);

impl AddrEndp15 {
    pub const fn address(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_address(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn endpoint(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_endpoint(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn intep_dir(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_intep_dir(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn intep_preamble(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_intep_preamble(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MainCtrl(pub u32);

impl MainCtrl {
    pub const fn controller_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_controller_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn host_ndevice(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_host_ndevice(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn sim_timing(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_sim_timing(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SofWr(pub u32);

impl SofWr {
    pub const fn set_count(&mut self, value: u32) { set(&mut self.0, 0, 11, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SofRd(pub u32);

impl SofRd {
    pub const fn count(self) -> u32 { get(self.0, 0, 11) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SieCtrl(pub u32);

impl SieCtrl {
    pub const fn start_trans(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_start_trans(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn send_setup(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_send_setup(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn send_data(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_send_data(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn receive_data(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_receive_data(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn stop_trans(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_stop_trans(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn preamble_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_preamble_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sof_sync(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_sof_sync(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn sof_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_sof_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn keep_alive_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_keep_alive_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn vbus_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_vbus_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn resume(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_resume(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn reset_bus(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_reset_bus(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn pulldown_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_pulldown_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn pullup_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_pullup_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn rpu_opt(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_rpu_opt(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn transceiver_pd(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_transceiver_pd(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn direct_dm(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_direct_dm(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn direct_dp(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_direct_dp(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn direct_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_direct_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn ep0_int_nak(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_ep0_int_nak(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn ep0_int_2buf(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_ep0_int_2buf(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn ep0_int_1buf(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_ep0_int_1buf(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn ep0_double_buf(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_ep0_double_buf(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ep0_int_stall(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ep0_int_stall(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SieStatus(pub u32);

impl SieStatus {
    pub const fn vbus_detected(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn line_state(self) -> u32 { get(self.0, 2, 2) }
    pub const fn suspended(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_suspended(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn speed(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_speed(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn vbus_over_curr(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn resume(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_resume(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn connected(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_connected(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn setup_rec(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_setup_rec(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn trans_complete(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_trans_complete(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn bus_reset(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_bus_reset(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn crc_error(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_crc_error(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn bit_stuff_error(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_bit_stuff_error(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn rx_overflow(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_rx_overflow(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn rx_timeout(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_rx_timeout(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn nak_rec(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_nak_rec(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn stall_rec(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_stall_rec(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn ack_rec(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_ack_rec(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn data_seq_error(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_data_seq_error(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEpCtrl(pub u32);

impl IntEpCtrl {
    pub const fn int_ep_active(self) -> u32 { get(self.0, 1, 15) }
    pub const fn set_int_ep_active(&mut self, value: u32) { set(&mut self.0, 1, 15, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BuffStatus(pub u32);

impl BuffStatus {
    pub const fn ep0_in(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ep0_in(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ep0_out(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ep0_out(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ep1_in(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ep1_in(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ep1_out(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ep1_out(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ep2_in(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ep2_in(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ep2_out(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ep2_out(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ep3_in(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ep3_in(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ep3_out(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ep3_out(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ep4_in(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ep4_in(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ep4_out(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ep4_out(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ep5_in(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ep5_in(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ep5_out(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ep5_out(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ep6_in(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_ep6_in(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn ep6_out(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ep6_out(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ep7_in(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ep7_in(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ep7_out(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_ep7_out(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn ep8_in(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ep8_in(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ep8_out(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_ep8_out(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn ep9_in(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_ep9_in(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn ep9_out(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_ep9_out(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn ep10_in(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_ep10_in(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn ep10_out(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_ep10_out(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn ep11_in(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_ep11_in(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn ep11_out(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_ep11_out(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn ep12_in(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_ep12_in(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn ep12_out(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_ep12_out(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn ep13_in(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_ep13_in(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn ep13_out(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_ep13_out(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn ep14_in(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_ep14_in(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn ep14_out(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_ep14_out(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn ep15_in(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_ep15_in(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ep15_out(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ep15_out(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BuffCpuShouldHandle(pub u32);

impl BuffCpuShouldHandle {
    pub const fn ep0_in(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn ep0_out(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn ep1_in(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn ep1_out(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn ep2_in(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn ep2_out(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn ep3_in(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn ep3_out(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn ep4_in(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn ep4_out(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn ep5_in(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn ep5_out(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn ep6_in(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn ep6_out(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn ep7_in(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn ep7_out(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn ep8_in(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn ep8_out(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn ep9_in(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn ep9_out(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn ep10_in(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn ep10_out(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn ep11_in(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn ep11_out(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn ep12_in(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn ep12_out(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn ep13_in(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn ep13_out(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn ep14_in(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn ep14_out(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn ep15_in(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn ep15_out(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EpAbort(pub u32);

impl EpAbort {
    pub const fn ep0_in(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ep0_in(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ep0_out(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ep0_out(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ep1_in(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ep1_in(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ep1_out(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ep1_out(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ep2_in(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ep2_in(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ep2_out(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ep2_out(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ep3_in(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ep3_in(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ep3_out(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ep3_out(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ep4_in(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ep4_in(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ep4_out(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ep4_out(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ep5_in(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ep5_in(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ep5_out(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ep5_out(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ep6_in(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_ep6_in(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn ep6_out(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ep6_out(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ep7_in(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ep7_in(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ep7_out(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_ep7_out(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn ep8_in(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ep8_in(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ep8_out(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_ep8_out(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn ep9_in(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_ep9_in(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn ep9_out(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_ep9_out(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn ep10_in(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_ep10_in(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn ep10_out(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_ep10_out(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn ep11_in(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_ep11_in(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn ep11_out(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_ep11_out(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn ep12_in(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_ep12_in(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn ep12_out(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_ep12_out(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn ep13_in(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_ep13_in(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn ep13_out(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_ep13_out(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn ep14_in(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_ep14_in(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn ep14_out(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_ep14_out(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn ep15_in(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_ep15_in(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ep15_out(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ep15_out(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EpAbortDone(pub u32);

impl EpAbortDone {
    pub const fn ep0_in(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ep0_in(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ep0_out(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ep0_out(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ep1_in(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ep1_in(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ep1_out(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ep1_out(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ep2_in(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ep2_in(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ep2_out(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ep2_out(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ep3_in(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ep3_in(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ep3_out(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ep3_out(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ep4_in(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ep4_in(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ep4_out(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ep4_out(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ep5_in(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ep5_in(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ep5_out(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ep5_out(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ep6_in(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_ep6_in(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn ep6_out(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ep6_out(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ep7_in(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ep7_in(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ep7_out(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_ep7_out(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn ep8_in(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ep8_in(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ep8_out(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_ep8_out(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn ep9_in(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_ep9_in(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn ep9_out(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_ep9_out(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn ep10_in(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_ep10_in(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn ep10_out(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_ep10_out(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn ep11_in(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_ep11_in(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn ep11_out(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_ep11_out(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn ep12_in(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_ep12_in(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn ep12_out(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_ep12_out(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn ep13_in(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_ep13_in(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn ep13_out(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_ep13_out(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn ep14_in(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_ep14_in(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn ep14_out(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_ep14_out(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn ep15_in(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_ep15_in(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ep15_out(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ep15_out(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EpStallArm(pub u32);

impl EpStallArm {
    pub const fn ep0_in(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ep0_in(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ep0_out(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ep0_out(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct NakPoll(pub u32);

impl NakPoll {
    pub const fn delay_ls(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_delay_ls(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
    pub const fn delay_fs(self) -> u32 { get(self.0, 16, 10) }
    pub const fn set_delay_fs(&mut self, value: u32) { set(&mut self.0, 16, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EpStatusStallNak(pub u32);

impl EpStatusStallNak {
    pub const fn ep0_in(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ep0_in(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ep0_out(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ep0_out(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ep1_in(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ep1_in(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ep1_out(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ep1_out(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ep2_in(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ep2_in(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ep2_out(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ep2_out(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ep3_in(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ep3_in(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ep3_out(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ep3_out(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ep4_in(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ep4_in(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ep4_out(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ep4_out(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ep5_in(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ep5_in(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ep5_out(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ep5_out(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ep6_in(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_ep6_in(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn ep6_out(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ep6_out(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ep7_in(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ep7_in(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ep7_out(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_ep7_out(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn ep8_in(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ep8_in(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ep8_out(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_ep8_out(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn ep9_in(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_ep9_in(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn ep9_out(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_ep9_out(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn ep10_in(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_ep10_in(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn ep10_out(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_ep10_out(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn ep11_in(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_ep11_in(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn ep11_out(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_ep11_out(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn ep12_in(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_ep12_in(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn ep12_out(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_ep12_out(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn ep13_in(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_ep13_in(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn ep13_out(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_ep13_out(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn ep14_in(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_ep14_in(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn ep14_out(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_ep14_out(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn ep15_in(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_ep15_in(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ep15_out(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ep15_out(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbMuxing(pub u32);

impl UsbMuxing {
    pub const fn to_phy(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_to_phy(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn to_extphy(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_to_extphy(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn to_digital_pad(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_to_digital_pad(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn softcon(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_softcon(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbPwr(pub u32);

impl UsbPwr {
    pub const fn vbus_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_vbus_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn vbus_en_override_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_vbus_en_override_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn vbus_detect(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_vbus_detect(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn vbus_detect_override_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_vbus_detect_override_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn overcurr_detect(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_overcurr_detect(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn overcurr_detect_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_overcurr_detect_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbphyDirect(pub u32);

impl UsbphyDirect {
    pub const fn dp_pullup_hisel(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dp_pullup_hisel(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn dp_pullup_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_dp_pullup_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn dp_pulldn_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_dp_pulldn_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn dm_pullup_hisel(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_dm_pullup_hisel(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn dm_pullup_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_dm_pullup_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dm_pulldn_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dm_pulldn_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn tx_dp_oe(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_tx_dp_oe(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn tx_dm_oe(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_tx_dm_oe(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn tx_dp(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_tx_dp(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn tx_dm(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_tx_dm(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn rx_pd(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_rx_pd(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn tx_pd(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_tx_pd(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn tx_fsslew(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_tx_fsslew(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn tx_diffmode(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_tx_diffmode(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn rx_dd(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn rx_dp(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn rx_dm(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn dp_ovcn(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn dm_ovcn(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn dp_ovv(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn dm_ovv(self) -> bool { get(self.0, 22, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbphyDirectOverride(pub u32);

impl UsbphyDirectOverride {
    pub const fn dp_pullup_hisel_override_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dp_pullup_hisel_override_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn dm_pullup_hisel_override_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_dm_pullup_hisel_override_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn dp_pullup_en_override_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_dp_pullup_en_override_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn dp_pulldn_en_override_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_dp_pulldn_en_override_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn dm_pulldn_en_override_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_dm_pulldn_en_override_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn tx_dp_oe_override_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_tx_dp_oe_override_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn tx_dm_oe_override_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_tx_dm_oe_override_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn tx_dp_override_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_tx_dp_override_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn tx_dm_override_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_tx_dm_override_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn rx_pd_override_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_rx_pd_override_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn tx_pd_override_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_tx_pd_override_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn tx_fsslew_override_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_tx_fsslew_override_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn dm_pullup_override_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_dm_pullup_override_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn tx_diffmode_override_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_tx_diffmode_override_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbphyTrim(pub u32);

impl UsbphyTrim {
    pub const fn dp_pulldn_trim(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_dp_pulldn_trim(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn dm_pulldn_trim(self) -> u32 { get(self.0, 8, 5) }
    pub const fn set_dm_pulldn_trim(&mut self, value: u32) { set(&mut self.0, 8, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr(pub u32);

impl Intr {
    pub const fn host_conn_dis(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn host_resume(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn host_sof(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn trans_complete(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn buff_status(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn error_data_seq(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn error_rx_timeout(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn error_rx_overflow(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn error_bit_stuff(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn error_crc(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn stall(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn vbus_detect(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn bus_reset(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn dev_conn_dis(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn dev_suspend(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn dev_resume_from_host(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn setup_req(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn dev_sof(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn abort_done(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn ep_stall_nak(self) -> bool { get(self.0, 19, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Inte(pub u32);

impl Inte {
    pub const fn host_conn_dis(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_host_conn_dis(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn host_resume(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_host_resume(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn host_sof(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_host_sof(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn trans_complete(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_trans_complete(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn buff_status(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_buff_status(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn error_data_seq(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_error_data_seq(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn error_rx_timeout(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_error_rx_timeout(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn error_rx_overflow(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_error_rx_overflow(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn error_bit_stuff(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_error_bit_stuff(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn error_crc(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_error_crc(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn stall(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_stall(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn vbus_detect(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_vbus_detect(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn bus_reset(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_bus_reset(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn dev_conn_dis(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_dev_conn_dis(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn dev_suspend(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_dev_suspend(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn dev_resume_from_host(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_dev_resume_from_host(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn setup_req(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_setup_req(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn dev_sof(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_dev_sof(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn abort_done(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_abort_done(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn ep_stall_nak(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_ep_stall_nak(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intf(pub u32);

impl Intf {
    pub const fn host_conn_dis(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_host_conn_dis(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn host_resume(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_host_resume(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn host_sof(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_host_sof(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn trans_complete(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_trans_complete(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn buff_status(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_buff_status(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn error_data_seq(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_error_data_seq(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn error_rx_timeout(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_error_rx_timeout(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn error_rx_overflow(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_error_rx_overflow(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn error_bit_stuff(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_error_bit_stuff(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn error_crc(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_error_crc(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn stall(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_stall(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn vbus_detect(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_vbus_detect(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn bus_reset(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_bus_reset(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn dev_conn_dis(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_dev_conn_dis(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn dev_suspend(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_dev_suspend(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn dev_resume_from_host(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_dev_resume_from_host(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn setup_req(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_setup_req(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn dev_sof(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_dev_sof(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn abort_done(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_abort_done(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn ep_stall_nak(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_ep_stall_nak(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ints(pub u32);

impl Ints {
    pub const fn host_conn_dis(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn host_resume(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn host_sof(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn trans_complete(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn buff_status(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn error_data_seq(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn error_rx_timeout(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn error_rx_overflow(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn error_bit_stuff(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn error_crc(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn stall(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn vbus_detect(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn bus_reset(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn dev_conn_dis(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn dev_suspend(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn dev_resume_from_host(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn setup_req(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn dev_sof(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn abort_done(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn ep_stall_nak(self) -> bool { get(self.0, 19, 1) != 0 }
}

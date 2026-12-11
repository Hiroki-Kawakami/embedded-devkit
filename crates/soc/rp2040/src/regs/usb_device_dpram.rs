/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2040.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct UsbDeviceDpram {
    address: usize,
}

impl UsbDeviceDpram {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn setup_packet_low(self) -> Reg<SetupPacketLow, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn setup_packet_high(self) -> Reg<SetupPacketHigh, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn ep_in_control(self, n: usize) -> Reg<EpInControl, RW> { assert!(n >= 1 && n < 16); unsafe { Reg::new(self.address + 0x0 + n * 0x8) } }
    pub const fn ep_out_control(self, n: usize) -> Reg<EpOutControl, RW> { assert!(n >= 1 && n < 16); unsafe { Reg::new(self.address + 0x4 + n * 0x8) } }
    pub const fn ep_in_buffer_control(self, n: usize) -> Reg<EpInBufferControl, RW> { assert!(n < 16); unsafe { Reg::new(self.address + 0x80 + n * 0x8) } }
    pub const fn ep_out_buffer_control(self, n: usize) -> Reg<EpOutBufferControl, RW> { assert!(n < 16); unsafe { Reg::new(self.address + 0x84 + n * 0x8) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetupPacketLow(pub u32);

impl SetupPacketLow {
    pub const fn bmrequesttype(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_bmrequesttype(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn brequest(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_brequest(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn wvalue(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_wvalue(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetupPacketHigh(pub u32);

impl SetupPacketHigh {
    pub const fn windex(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_windex(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn wlength(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_wlength(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EpInControl(pub u32);

impl EpInControl {
    pub const fn buffer_address(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_buffer_address(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn interrupt_on_nak(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_interrupt_on_nak(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn interrupt_on_stall(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_interrupt_on_stall(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn endpoint_type(self) -> u32 { get(self.0, 26, 2) }
    pub const fn set_endpoint_type(&mut self, value: u32) { set(&mut self.0, 26, 2, value) }
    pub const fn interrupt_per_double_buff(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_interrupt_per_double_buff(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn interrupt_per_buff(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_interrupt_per_buff(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn double_buffered(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_double_buffered(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn enable(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_enable(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EpOutControl(pub u32);

impl EpOutControl {
    pub const fn buffer_address(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_buffer_address(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn interrupt_on_nak(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_interrupt_on_nak(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn interrupt_on_stall(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_interrupt_on_stall(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn endpoint_type(self) -> u32 { get(self.0, 26, 2) }
    pub const fn set_endpoint_type(&mut self, value: u32) { set(&mut self.0, 26, 2, value) }
    pub const fn interrupt_per_double_buff(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_interrupt_per_double_buff(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn interrupt_per_buff(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_interrupt_per_buff(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn double_buffered(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_double_buffered(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn enable(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_enable(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EpInBufferControl(pub u32);

impl EpInBufferControl {
    pub const fn length_0(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_length_0(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
    pub const fn available_0(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_available_0(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn stall(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_stall(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reset(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_reset(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn pid_0(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_pid_0(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn last_0(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_last_0(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn full_0(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_full_0(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn length_1(self) -> u32 { get(self.0, 16, 10) }
    pub const fn set_length_1(&mut self, value: u32) { set(&mut self.0, 16, 10, value) }
    pub const fn available_1(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_available_1(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn double_buffer_iso_offset(self) -> u32 { get(self.0, 27, 2) }
    pub const fn set_double_buffer_iso_offset(&mut self, value: u32) { set(&mut self.0, 27, 2, value) }
    pub const fn pid_1(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_pid_1(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn last_1(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_last_1(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn full_1(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_full_1(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EpOutBufferControl(pub u32);

impl EpOutBufferControl {
    pub const fn length_0(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_length_0(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
    pub const fn available_0(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_available_0(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn stall(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_stall(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reset(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_reset(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn pid_0(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_pid_0(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn last_0(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_last_0(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn full_0(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_full_0(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn length_1(self) -> u32 { get(self.0, 16, 10) }
    pub const fn set_length_1(&mut self, value: u32) { set(&mut self.0, 16, 10, value) }
    pub const fn available_1(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_available_1(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn double_buffer_iso_offset(self) -> u32 { get(self.0, 27, 2) }
    pub const fn set_double_buffer_iso_offset(&mut self, value: u32) { set(&mut self.0, 27, 2, value) }
    pub const fn pid_1(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_pid_1(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn last_1(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_last_1(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn full_1(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_full_1(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

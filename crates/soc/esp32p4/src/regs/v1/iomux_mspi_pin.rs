/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/iomux_mspi_pin_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct IomuxMspiPin {
    address: usize,
}

impl IomuxMspiPin {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn clk_en0(self) -> Reg<ClkEn0, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn flash_cs_pin0(self) -> Reg<FlashCsPin0, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn flash_q_pin0(self) -> Reg<FlashQPin0, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn flash_wp_pin0(self) -> Reg<FlashWpPin0, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn flash_hold_pin0(self) -> Reg<FlashHoldPin0, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn flash_ck_pin0(self) -> Reg<FlashCkPin0, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn flash_d_pin0(self) -> Reg<FlashDPin0, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn psram_d_pin0(self) -> Reg<PsramDPin0, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn psram_q_pin0(self) -> Reg<PsramQPin0, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn psram_wp_pin0(self) -> Reg<PsramWpPin0, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn psram_hold_pin0(self) -> Reg<PsramHoldPin0, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn psram_dq4_pin0(self) -> Reg<PsramDq4Pin0, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn psram_dq5_pin0(self) -> Reg<PsramDq5Pin0, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn psram_dq6_pin0(self) -> Reg<PsramDq6Pin0, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn psram_dq7_pin0(self) -> Reg<PsramDq7Pin0, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn psram_dqs_pin0(self, n: usize) -> Reg<PsramDqsPin0, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x3c + n * 0x2c) } }
    pub const fn psram_ck_pin0(self) -> Reg<PsramCkPin0, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn psram_cs_pin0(self) -> Reg<PsramCsPin0, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn psram_dq8_pin0(self) -> Reg<PsramDq8Pin0, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn psram_dq9_pin0(self) -> Reg<PsramDq9Pin0, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn psram_dq10_pin0(self) -> Reg<PsramDq10Pin0, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn psram_dq11_pin0(self) -> Reg<PsramDq11Pin0, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn psram_dq12_pin0(self) -> Reg<PsramDq12Pin0, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn psram_dq13_pin0(self) -> Reg<PsramDq13Pin0, RW> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn psram_dq14_pin0(self) -> Reg<PsramDq14Pin0, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn psram_dq15_pin0(self) -> Reg<PsramDq15Pin0, RW> { unsafe { Reg::new(self.address + 0x64) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkEn0(pub u32);

impl ClkEn0 {
    pub const fn reg_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FlashCsPin0(pub u32);

impl FlashCsPin0 {
    pub const fn reg_flash_cs_hys(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_flash_cs_hys(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_flash_cs_ie(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_flash_cs_ie(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_flash_cs_wpu(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_flash_cs_wpu(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_flash_cs_wpd(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_flash_cs_wpd(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_flash_cs_drv(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_reg_flash_cs_drv(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FlashQPin0(pub u32);

impl FlashQPin0 {
    pub const fn reg_flash_q_hys(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_flash_q_hys(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_flash_q_ie(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_flash_q_ie(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_flash_q_wpu(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_flash_q_wpu(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_flash_q_wpd(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_flash_q_wpd(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_flash_q_drv(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_reg_flash_q_drv(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FlashWpPin0(pub u32);

impl FlashWpPin0 {
    pub const fn reg_flash_wp_hys(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_flash_wp_hys(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_flash_wp_ie(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_flash_wp_ie(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_flash_wp_wpu(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_flash_wp_wpu(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_flash_wp_wpd(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_flash_wp_wpd(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_flash_wp_drv(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_reg_flash_wp_drv(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FlashHoldPin0(pub u32);

impl FlashHoldPin0 {
    pub const fn reg_flash_hold_hys(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_flash_hold_hys(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_flash_hold_ie(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_flash_hold_ie(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_flash_hold_wpu(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_flash_hold_wpu(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_flash_hold_wpd(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_flash_hold_wpd(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_flash_hold_drv(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_reg_flash_hold_drv(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FlashCkPin0(pub u32);

impl FlashCkPin0 {
    pub const fn reg_flash_ck_hys(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_flash_ck_hys(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_flash_ck_ie(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_flash_ck_ie(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_flash_ck_wpu(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_flash_ck_wpu(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_flash_ck_wpd(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_flash_ck_wpd(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_flash_ck_drv(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_reg_flash_ck_drv(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FlashDPin0(pub u32);

impl FlashDPin0 {
    pub const fn reg_flash_d_hys(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_flash_d_hys(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_flash_d_ie(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_flash_d_ie(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_flash_d_wpu(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_flash_d_wpu(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_flash_d_wpd(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_flash_d_wpd(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_flash_d_drv(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_reg_flash_d_drv(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramDPin0(pub u32);

impl PsramDPin0 {
    pub const fn reg_psram_d_dli(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_psram_d_dli(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_psram_d_dlc(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_psram_d_dlc(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_psram_d_hys(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_psram_d_hys(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_psram_d_ie(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_psram_d_ie(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_psram_d_wpu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_psram_d_wpu(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_psram_d_wpd(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_psram_d_wpd(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_psram_d_drv(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_psram_d_drv(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramQPin0(pub u32);

impl PsramQPin0 {
    pub const fn reg_psram_q_dli(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_psram_q_dli(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_psram_q_dlc(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_psram_q_dlc(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_psram_q_hys(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_psram_q_hys(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_psram_q_ie(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_psram_q_ie(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_psram_q_wpu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_psram_q_wpu(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_psram_q_wpd(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_psram_q_wpd(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_psram_q_drv(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_psram_q_drv(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramWpPin0(pub u32);

impl PsramWpPin0 {
    pub const fn reg_psram_wp_dli(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_psram_wp_dli(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_psram_wp_dlc(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_psram_wp_dlc(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_psram_wp_hys(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_psram_wp_hys(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_psram_wp_ie(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_psram_wp_ie(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_psram_wp_wpu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_psram_wp_wpu(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_psram_wp_wpd(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_psram_wp_wpd(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_psram_wp_drv(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_psram_wp_drv(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramHoldPin0(pub u32);

impl PsramHoldPin0 {
    pub const fn reg_psram_hold_dli(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_psram_hold_dli(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_psram_hold_dlc(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_psram_hold_dlc(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_psram_hold_hys(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_psram_hold_hys(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_psram_hold_ie(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_psram_hold_ie(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_psram_hold_wpu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_psram_hold_wpu(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_psram_hold_wpd(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_psram_hold_wpd(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_psram_hold_drv(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_psram_hold_drv(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramDq4Pin0(pub u32);

impl PsramDq4Pin0 {
    pub const fn reg_psram_dq4_dli(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_psram_dq4_dli(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_psram_dq4_dlc(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_psram_dq4_dlc(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_psram_dq4_hys(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_psram_dq4_hys(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_psram_dq4_ie(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_psram_dq4_ie(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_psram_dq4_wpu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_psram_dq4_wpu(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_psram_dq4_wpd(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_psram_dq4_wpd(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_psram_dq4_drv(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_psram_dq4_drv(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramDq5Pin0(pub u32);

impl PsramDq5Pin0 {
    pub const fn reg_psram_dq5_dli(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_psram_dq5_dli(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_psram_dq5_dlc(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_psram_dq5_dlc(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_psram_dq5_hys(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_psram_dq5_hys(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_psram_dq5_ie(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_psram_dq5_ie(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_psram_dq5_wpu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_psram_dq5_wpu(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_psram_dq5_wpd(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_psram_dq5_wpd(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_psram_dq5_drv(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_psram_dq5_drv(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramDq6Pin0(pub u32);

impl PsramDq6Pin0 {
    pub const fn reg_psram_dq6_dli(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_psram_dq6_dli(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_psram_dq6_dlc(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_psram_dq6_dlc(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_psram_dq6_hys(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_psram_dq6_hys(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_psram_dq6_ie(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_psram_dq6_ie(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_psram_dq6_wpu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_psram_dq6_wpu(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_psram_dq6_wpd(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_psram_dq6_wpd(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_psram_dq6_drv(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_psram_dq6_drv(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramDq7Pin0(pub u32);

impl PsramDq7Pin0 {
    pub const fn reg_psram_dq7_dli(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_psram_dq7_dli(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_psram_dq7_dlc(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_psram_dq7_dlc(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_psram_dq7_hys(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_psram_dq7_hys(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_psram_dq7_ie(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_psram_dq7_ie(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_psram_dq7_wpu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_psram_dq7_wpu(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_psram_dq7_wpd(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_psram_dq7_wpd(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_psram_dq7_drv(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_psram_dq7_drv(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramDqsPin0(pub u32);

impl PsramDqsPin0 {
    pub const fn reg_psram_dqs_xpd(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_psram_dqs_xpd(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_psram_dqs_phase(self) -> u32 { get(self.0, 1, 2) }
    pub const fn set_reg_psram_dqs_phase(&mut self, value: u32) { set(&mut self.0, 1, 2, value) }
    pub const fn reg_psram_dqs_dli(self) -> u32 { get(self.0, 3, 4) }
    pub const fn set_reg_psram_dqs_dli(&mut self, value: u32) { set(&mut self.0, 3, 4, value) }
    pub const fn reg_psram_dqs_delay_90(self) -> u32 { get(self.0, 7, 4) }
    pub const fn set_reg_psram_dqs_delay_90(&mut self, value: u32) { set(&mut self.0, 7, 4, value) }
    pub const fn reg_psram_dqs_hys(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_psram_dqs_hys(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_psram_dqs_ie(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_reg_psram_dqs_ie(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn reg_psram_dqs_wpu(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_reg_psram_dqs_wpu(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn reg_psram_dqs_wpd(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_reg_psram_dqs_wpd(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn reg_psram_dqs_drv(self) -> u32 { get(self.0, 15, 2) }
    pub const fn set_reg_psram_dqs_drv(&mut self, value: u32) { set(&mut self.0, 15, 2, value) }
    pub const fn reg_psram_dqs_delay_270(self) -> u32 { get(self.0, 17, 4) }
    pub const fn set_reg_psram_dqs_delay_270(&mut self, value: u32) { set(&mut self.0, 17, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramCkPin0(pub u32);

impl PsramCkPin0 {
    pub const fn reg_psram_ck_dli(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_psram_ck_dli(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_psram_ck_dlc(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_psram_ck_dlc(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_psram_ck_hys(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_psram_ck_hys(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_psram_ck_ie(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_psram_ck_ie(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_psram_ck_wpu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_psram_ck_wpu(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_psram_ck_wpd(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_psram_ck_wpd(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_psram_ck_drv(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_psram_ck_drv(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramCsPin0(pub u32);

impl PsramCsPin0 {
    pub const fn reg_psram_cs_dli(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_psram_cs_dli(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_psram_cs_dlc(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_psram_cs_dlc(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_psram_cs_hys(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_psram_cs_hys(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_psram_cs_ie(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_psram_cs_ie(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_psram_cs_wpu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_psram_cs_wpu(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_psram_cs_wpd(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_psram_cs_wpd(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_psram_cs_drv(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_psram_cs_drv(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramDq8Pin0(pub u32);

impl PsramDq8Pin0 {
    pub const fn reg_psram_dq8_dli(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_psram_dq8_dli(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_psram_dq8_dlc(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_psram_dq8_dlc(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_psram_dq8_hys(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_psram_dq8_hys(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_psram_dq8_ie(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_psram_dq8_ie(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_psram_dq8_wpu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_psram_dq8_wpu(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_psram_dq8_wpd(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_psram_dq8_wpd(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_psram_dq8_drv(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_psram_dq8_drv(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramDq9Pin0(pub u32);

impl PsramDq9Pin0 {
    pub const fn reg_psram_dq9_dli(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_psram_dq9_dli(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_psram_dq9_dlc(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_psram_dq9_dlc(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_psram_dq9_hys(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_psram_dq9_hys(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_psram_dq9_ie(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_psram_dq9_ie(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_psram_dq9_wpu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_psram_dq9_wpu(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_psram_dq9_wpd(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_psram_dq9_wpd(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_psram_dq9_drv(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_psram_dq9_drv(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramDq10Pin0(pub u32);

impl PsramDq10Pin0 {
    pub const fn reg_psram_dq10_dli(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_psram_dq10_dli(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_psram_dq10_dlc(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_psram_dq10_dlc(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_psram_dq10_hys(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_psram_dq10_hys(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_psram_dq10_ie(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_psram_dq10_ie(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_psram_dq10_wpu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_psram_dq10_wpu(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_psram_dq10_wpd(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_psram_dq10_wpd(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_psram_dq10_drv(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_psram_dq10_drv(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramDq11Pin0(pub u32);

impl PsramDq11Pin0 {
    pub const fn reg_psram_dq11_dli(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_psram_dq11_dli(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_psram_dq11_dlc(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_psram_dq11_dlc(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_psram_dq11_hys(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_psram_dq11_hys(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_psram_dq11_ie(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_psram_dq11_ie(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_psram_dq11_wpu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_psram_dq11_wpu(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_psram_dq11_wpd(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_psram_dq11_wpd(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_psram_dq11_drv(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_psram_dq11_drv(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramDq12Pin0(pub u32);

impl PsramDq12Pin0 {
    pub const fn reg_psram_dq12_dli(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_psram_dq12_dli(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_psram_dq12_dlc(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_psram_dq12_dlc(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_psram_dq12_hys(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_psram_dq12_hys(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_psram_dq12_ie(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_psram_dq12_ie(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_psram_dq12_wpu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_psram_dq12_wpu(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_psram_dq12_wpd(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_psram_dq12_wpd(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_psram_dq12_drv(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_psram_dq12_drv(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramDq13Pin0(pub u32);

impl PsramDq13Pin0 {
    pub const fn reg_psram_dq13_dli(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_psram_dq13_dli(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_psram_dq13_dlc(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_psram_dq13_dlc(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_psram_dq13_hys(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_psram_dq13_hys(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_psram_dq13_ie(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_psram_dq13_ie(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_psram_dq13_wpu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_psram_dq13_wpu(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_psram_dq13_wpd(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_psram_dq13_wpd(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_psram_dq13_drv(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_psram_dq13_drv(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramDq14Pin0(pub u32);

impl PsramDq14Pin0 {
    pub const fn reg_psram_dq14_dli(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_psram_dq14_dli(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_psram_dq14_dlc(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_psram_dq14_dlc(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_psram_dq14_hys(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_psram_dq14_hys(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_psram_dq14_ie(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_psram_dq14_ie(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_psram_dq14_wpu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_psram_dq14_wpu(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_psram_dq14_wpd(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_psram_dq14_wpd(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_psram_dq14_drv(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_psram_dq14_drv(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PsramDq15Pin0(pub u32);

impl PsramDq15Pin0 {
    pub const fn reg_psram_dq15_dli(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_psram_dq15_dli(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_psram_dq15_dlc(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_psram_dq15_dlc(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_psram_dq15_hys(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_psram_dq15_hys(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_psram_dq15_ie(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_psram_dq15_ie(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_psram_dq15_wpu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_psram_dq15_wpu(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_psram_dq15_wpd(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_psram_dq15_wpd(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_psram_dq15_drv(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_reg_psram_dq15_drv(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
}

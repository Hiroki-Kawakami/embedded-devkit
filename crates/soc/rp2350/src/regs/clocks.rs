/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Clocks {
    address: usize,
}

impl Clocks {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn clk_gpout_ctrl(self, n: usize) -> Reg<ClkGpoutCtrl, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x0 + n * 0xc) } }
    pub const fn clk_gpout_div(self, n: usize) -> Reg<ClkGpoutDiv, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x4 + n * 0xc) } }
    pub const fn clk_gpout_selected(self, n: usize) -> Reg<ClkGpoutSelected, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x8 + n * 0xc) } }
    pub const fn clk_ref_ctrl(self) -> Reg<ClkRefCtrl, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn clk_ref_div(self) -> Reg<ClkRefDiv, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn clk_ref_selected(self) -> Reg<ClkRefSelected, R> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn clk_sys_ctrl(self) -> Reg<ClkSysCtrl, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn clk_sys_div(self) -> Reg<ClkSysDiv, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn clk_sys_selected(self) -> Reg<ClkSysSelected, R> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn clk_peri_ctrl(self) -> Reg<ClkPeriCtrl, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn clk_peri_div(self) -> Reg<ClkPeriDiv, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn clk_peri_selected(self) -> Reg<ClkPeriSelected, R> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn clk_hstx_ctrl(self) -> Reg<ClkHstxCtrl, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn clk_hstx_div(self) -> Reg<ClkHstxDiv, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn clk_hstx_selected(self) -> Reg<ClkHstxSelected, R> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn clk_usb_ctrl(self) -> Reg<ClkUsbCtrl, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn clk_usb_div(self) -> Reg<ClkUsbDiv, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn clk_usb_selected(self) -> Reg<ClkUsbSelected, R> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn clk_adc_ctrl(self) -> Reg<ClkAdcCtrl, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn clk_adc_div(self) -> Reg<ClkAdcDiv, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn clk_adc_selected(self) -> Reg<ClkAdcSelected, R> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn dftclk_xosc_ctrl(self) -> Reg<DftclkXoscCtrl, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn dftclk_rosc_ctrl(self) -> Reg<DftclkRoscCtrl, RW> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn dftclk_lposc_ctrl(self) -> Reg<DftclkLposcCtrl, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn clk_sys_resus_ctrl(self) -> Reg<ClkSysResusCtrl, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn clk_sys_resus_status(self) -> Reg<ClkSysResusStatus, R> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn fc0_ref_khz(self) -> Reg<Fc0RefKhz, RW> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn fc0_min_khz(self) -> Reg<Fc0MinKhz, RW> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn fc0_max_khz(self) -> Reg<Fc0MaxKhz, RW> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn fc0_delay(self) -> Reg<Fc0Delay, RW> { unsafe { Reg::new(self.address + 0x98) } }
    pub const fn fc0_interval(self) -> Reg<Fc0Interval, RW> { unsafe { Reg::new(self.address + 0x9c) } }
    pub const fn fc0_src(self) -> Reg<Fc0Src, RW> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn fc0_status(self) -> Reg<Fc0Status, R> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn fc0_result(self) -> Reg<Fc0Result, R> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn wake_en0(self) -> Reg<WakeEn0, RW> { unsafe { Reg::new(self.address + 0xac) } }
    pub const fn wake_en1(self) -> Reg<WakeEn1, RW> { unsafe { Reg::new(self.address + 0xb0) } }
    pub const fn sleep_en0(self) -> Reg<SleepEn0, RW> { unsafe { Reg::new(self.address + 0xb4) } }
    pub const fn sleep_en1(self) -> Reg<SleepEn1, RW> { unsafe { Reg::new(self.address + 0xb8) } }
    pub const fn enabled0(self) -> Reg<Enabled0, R> { unsafe { Reg::new(self.address + 0xbc) } }
    pub const fn enabled1(self) -> Reg<Enabled1, R> { unsafe { Reg::new(self.address + 0xc0) } }
    pub const fn intr(self) -> Reg<Intr, R> { unsafe { Reg::new(self.address + 0xc4) } }
    pub const fn inte(self) -> Reg<Inte, RW> { unsafe { Reg::new(self.address + 0xc8) } }
    pub const fn intf(self) -> Reg<Intf, RW> { unsafe { Reg::new(self.address + 0xcc) } }
    pub const fn ints(self) -> Reg<Ints, R> { unsafe { Reg::new(self.address + 0xd0) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkGpoutCtrl(pub u32);

impl ClkGpoutCtrl {
    pub const fn auxsrc(self) -> u32 { get(self.0, 5, 4) }
    pub const fn set_auxsrc(&mut self, value: u32) { set(&mut self.0, 5, 4, value) }
    pub const fn kill(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_kill(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn enable(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_enable(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn dc50(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_dc50(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn phase(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_phase(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn nudge(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_nudge(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn enabled(self) -> bool { get(self.0, 28, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkGpoutDiv(pub u32);

impl ClkGpoutDiv {
    pub const fn frac(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_frac(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn int(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_int(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkGpoutSelected(pub u32);

impl ClkGpoutSelected {
    pub const fn clk_gpout_selected(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkRefCtrl(pub u32);

impl ClkRefCtrl {
    pub const fn src(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_src(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn auxsrc(self) -> u32 { get(self.0, 5, 2) }
    pub const fn set_auxsrc(&mut self, value: u32) { set(&mut self.0, 5, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkRefDiv(pub u32);

impl ClkRefDiv {
    pub const fn int(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_int(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkRefSelected(pub u32);

impl ClkRefSelected {
    pub const fn clk_ref_selected(self) -> u32 { get(self.0, 0, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkSysCtrl(pub u32);

impl ClkSysCtrl {
    pub const fn src(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_src(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn auxsrc(self) -> u32 { get(self.0, 5, 3) }
    pub const fn set_auxsrc(&mut self, value: u32) { set(&mut self.0, 5, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkSysDiv(pub u32);

impl ClkSysDiv {
    pub const fn frac(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_frac(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn int(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_int(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkSysSelected(pub u32);

impl ClkSysSelected {
    pub const fn clk_sys_selected(self) -> u32 { get(self.0, 0, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkPeriCtrl(pub u32);

impl ClkPeriCtrl {
    pub const fn auxsrc(self) -> u32 { get(self.0, 5, 3) }
    pub const fn set_auxsrc(&mut self, value: u32) { set(&mut self.0, 5, 3, value) }
    pub const fn kill(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_kill(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn enable(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_enable(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn enabled(self) -> bool { get(self.0, 28, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkPeriDiv(pub u32);

impl ClkPeriDiv {
    pub const fn int(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_int(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkPeriSelected(pub u32);

impl ClkPeriSelected {
    pub const fn clk_peri_selected(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkHstxCtrl(pub u32);

impl ClkHstxCtrl {
    pub const fn auxsrc(self) -> u32 { get(self.0, 5, 3) }
    pub const fn set_auxsrc(&mut self, value: u32) { set(&mut self.0, 5, 3, value) }
    pub const fn kill(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_kill(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn enable(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_enable(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn phase(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_phase(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn nudge(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_nudge(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn enabled(self) -> bool { get(self.0, 28, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkHstxDiv(pub u32);

impl ClkHstxDiv {
    pub const fn int(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_int(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkHstxSelected(pub u32);

impl ClkHstxSelected {
    pub const fn clk_hstx_selected(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkUsbCtrl(pub u32);

impl ClkUsbCtrl {
    pub const fn auxsrc(self) -> u32 { get(self.0, 5, 3) }
    pub const fn set_auxsrc(&mut self, value: u32) { set(&mut self.0, 5, 3, value) }
    pub const fn kill(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_kill(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn enable(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_enable(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn phase(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_phase(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn nudge(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_nudge(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn enabled(self) -> bool { get(self.0, 28, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkUsbDiv(pub u32);

impl ClkUsbDiv {
    pub const fn int(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_int(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkUsbSelected(pub u32);

impl ClkUsbSelected {
    pub const fn clk_usb_selected(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkAdcCtrl(pub u32);

impl ClkAdcCtrl {
    pub const fn auxsrc(self) -> u32 { get(self.0, 5, 3) }
    pub const fn set_auxsrc(&mut self, value: u32) { set(&mut self.0, 5, 3, value) }
    pub const fn kill(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_kill(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn enable(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_enable(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn phase(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_phase(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn nudge(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_nudge(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn enabled(self) -> bool { get(self.0, 28, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkAdcDiv(pub u32);

impl ClkAdcDiv {
    pub const fn int(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_int(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkAdcSelected(pub u32);

impl ClkAdcSelected {
    pub const fn clk_adc_selected(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DftclkXoscCtrl(pub u32);

impl DftclkXoscCtrl {
    pub const fn src(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_src(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DftclkRoscCtrl(pub u32);

impl DftclkRoscCtrl {
    pub const fn src(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_src(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DftclkLposcCtrl(pub u32);

impl DftclkLposcCtrl {
    pub const fn src(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_src(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkSysResusCtrl(pub u32);

impl ClkSysResusCtrl {
    pub const fn timeout(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_timeout(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn enable(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_enable(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn frce(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_frce(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn clear(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_clear(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkSysResusStatus(pub u32);

impl ClkSysResusStatus {
    pub const fn resussed(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Fc0RefKhz(pub u32);

impl Fc0RefKhz {
    pub const fn fc0_ref_khz(self) -> u32 { get(self.0, 0, 20) }
    pub const fn set_fc0_ref_khz(&mut self, value: u32) { set(&mut self.0, 0, 20, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Fc0MinKhz(pub u32);

impl Fc0MinKhz {
    pub const fn fc0_min_khz(self) -> u32 { get(self.0, 0, 25) }
    pub const fn set_fc0_min_khz(&mut self, value: u32) { set(&mut self.0, 0, 25, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Fc0MaxKhz(pub u32);

impl Fc0MaxKhz {
    pub const fn fc0_max_khz(self) -> u32 { get(self.0, 0, 25) }
    pub const fn set_fc0_max_khz(&mut self, value: u32) { set(&mut self.0, 0, 25, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Fc0Delay(pub u32);

impl Fc0Delay {
    pub const fn fc0_delay(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_fc0_delay(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Fc0Interval(pub u32);

impl Fc0Interval {
    pub const fn fc0_interval(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_fc0_interval(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Fc0Src(pub u32);

impl Fc0Src {
    pub const fn fc0_src(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_fc0_src(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Fc0Status(pub u32);

impl Fc0Status {
    pub const fn pass(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn done(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn running(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn waiting(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn fail(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn slow(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn fast(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn died(self) -> bool { get(self.0, 28, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Fc0Result(pub u32);

impl Fc0Result {
    pub const fn frac(self) -> u32 { get(self.0, 0, 5) }
    pub const fn khz(self) -> u32 { get(self.0, 5, 25) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WakeEn0(pub u32);

impl WakeEn0 {
    pub const fn clk_sys_clocks(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_sys_clocks(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn clk_sys_accessctrl(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_clk_sys_accessctrl(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn clk_adc(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_clk_adc(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn clk_sys_adc(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_clk_sys_adc(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn clk_sys_bootram(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_clk_sys_bootram(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn clk_sys_busctrl(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_clk_sys_busctrl(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn clk_sys_busfabric(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_clk_sys_busfabric(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn clk_sys_dma(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_clk_sys_dma(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn clk_sys_glitch_detector(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_clk_sys_glitch_detector(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn clk_hstx(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_clk_hstx(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn clk_sys_hstx(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_clk_sys_hstx(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn clk_sys_i2c0(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_clk_sys_i2c0(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn clk_sys_i2c1(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_clk_sys_i2c1(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn clk_sys_io(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_clk_sys_io(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn clk_sys_jtag(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_clk_sys_jtag(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn clk_ref_otp(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_clk_ref_otp(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn clk_sys_otp(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_clk_sys_otp(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn clk_sys_pads(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_clk_sys_pads(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn clk_sys_pio0(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_clk_sys_pio0(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn clk_sys_pio1(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_clk_sys_pio1(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn clk_sys_pio2(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_clk_sys_pio2(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn clk_sys_pll_sys(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_clk_sys_pll_sys(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn clk_sys_pll_usb(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_clk_sys_pll_usb(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn clk_ref_powman(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_clk_ref_powman(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn clk_sys_powman(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_clk_sys_powman(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn clk_sys_pwm(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_clk_sys_pwm(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn clk_sys_resets(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_clk_sys_resets(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn clk_sys_rom(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_clk_sys_rom(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn clk_sys_rosc(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_clk_sys_rosc(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn clk_sys_psm(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_clk_sys_psm(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn clk_sys_sha256(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_clk_sys_sha256(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn clk_sys_sio(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_sys_sio(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WakeEn1(pub u32);

impl WakeEn1 {
    pub const fn clk_peri_spi0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_peri_spi0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn clk_sys_spi0(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_clk_sys_spi0(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn clk_peri_spi1(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_clk_peri_spi1(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn clk_sys_spi1(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_clk_sys_spi1(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn clk_sys_sram0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_clk_sys_sram0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn clk_sys_sram1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_clk_sys_sram1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn clk_sys_sram2(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_clk_sys_sram2(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn clk_sys_sram3(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_clk_sys_sram3(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn clk_sys_sram4(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_clk_sys_sram4(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn clk_sys_sram5(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_clk_sys_sram5(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn clk_sys_sram6(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_clk_sys_sram6(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn clk_sys_sram7(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_clk_sys_sram7(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn clk_sys_sram8(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_clk_sys_sram8(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn clk_sys_sram9(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_clk_sys_sram9(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn clk_sys_syscfg(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_clk_sys_syscfg(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn clk_sys_sysinfo(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_clk_sys_sysinfo(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn clk_sys_tbman(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_clk_sys_tbman(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn clk_ref_ticks(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_clk_ref_ticks(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn clk_sys_ticks(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_clk_sys_ticks(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn clk_sys_timer0(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_clk_sys_timer0(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn clk_sys_timer1(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_clk_sys_timer1(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn clk_sys_trng(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_clk_sys_trng(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn clk_peri_uart0(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_clk_peri_uart0(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn clk_sys_uart0(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_clk_sys_uart0(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn clk_peri_uart1(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_clk_peri_uart1(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn clk_sys_uart1(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_clk_sys_uart1(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn clk_sys_usbctrl(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_clk_sys_usbctrl(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn clk_usb(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_clk_usb(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn clk_sys_watchdog(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_clk_sys_watchdog(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn clk_sys_xip(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_clk_sys_xip(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn clk_sys_xosc(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_clk_sys_xosc(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SleepEn0(pub u32);

impl SleepEn0 {
    pub const fn clk_sys_clocks(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_sys_clocks(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn clk_sys_accessctrl(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_clk_sys_accessctrl(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn clk_adc(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_clk_adc(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn clk_sys_adc(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_clk_sys_adc(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn clk_sys_bootram(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_clk_sys_bootram(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn clk_sys_busctrl(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_clk_sys_busctrl(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn clk_sys_busfabric(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_clk_sys_busfabric(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn clk_sys_dma(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_clk_sys_dma(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn clk_sys_glitch_detector(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_clk_sys_glitch_detector(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn clk_hstx(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_clk_hstx(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn clk_sys_hstx(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_clk_sys_hstx(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn clk_sys_i2c0(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_clk_sys_i2c0(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn clk_sys_i2c1(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_clk_sys_i2c1(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn clk_sys_io(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_clk_sys_io(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn clk_sys_jtag(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_clk_sys_jtag(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn clk_ref_otp(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_clk_ref_otp(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn clk_sys_otp(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_clk_sys_otp(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn clk_sys_pads(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_clk_sys_pads(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn clk_sys_pio0(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_clk_sys_pio0(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn clk_sys_pio1(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_clk_sys_pio1(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn clk_sys_pio2(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_clk_sys_pio2(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn clk_sys_pll_sys(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_clk_sys_pll_sys(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn clk_sys_pll_usb(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_clk_sys_pll_usb(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn clk_ref_powman(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_clk_ref_powman(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn clk_sys_powman(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_clk_sys_powman(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn clk_sys_pwm(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_clk_sys_pwm(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn clk_sys_resets(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_clk_sys_resets(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn clk_sys_rom(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_clk_sys_rom(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn clk_sys_rosc(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_clk_sys_rosc(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn clk_sys_psm(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_clk_sys_psm(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn clk_sys_sha256(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_clk_sys_sha256(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn clk_sys_sio(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_sys_sio(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SleepEn1(pub u32);

impl SleepEn1 {
    pub const fn clk_peri_spi0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_peri_spi0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn clk_sys_spi0(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_clk_sys_spi0(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn clk_peri_spi1(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_clk_peri_spi1(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn clk_sys_spi1(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_clk_sys_spi1(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn clk_sys_sram0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_clk_sys_sram0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn clk_sys_sram1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_clk_sys_sram1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn clk_sys_sram2(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_clk_sys_sram2(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn clk_sys_sram3(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_clk_sys_sram3(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn clk_sys_sram4(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_clk_sys_sram4(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn clk_sys_sram5(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_clk_sys_sram5(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn clk_sys_sram6(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_clk_sys_sram6(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn clk_sys_sram7(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_clk_sys_sram7(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn clk_sys_sram8(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_clk_sys_sram8(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn clk_sys_sram9(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_clk_sys_sram9(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn clk_sys_syscfg(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_clk_sys_syscfg(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn clk_sys_sysinfo(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_clk_sys_sysinfo(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn clk_sys_tbman(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_clk_sys_tbman(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn clk_ref_ticks(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_clk_ref_ticks(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn clk_sys_ticks(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_clk_sys_ticks(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn clk_sys_timer0(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_clk_sys_timer0(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn clk_sys_timer1(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_clk_sys_timer1(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn clk_sys_trng(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_clk_sys_trng(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn clk_peri_uart0(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_clk_peri_uart0(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn clk_sys_uart0(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_clk_sys_uart0(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn clk_peri_uart1(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_clk_peri_uart1(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn clk_sys_uart1(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_clk_sys_uart1(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn clk_sys_usbctrl(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_clk_sys_usbctrl(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn clk_usb(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_clk_usb(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn clk_sys_watchdog(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_clk_sys_watchdog(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn clk_sys_xip(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_clk_sys_xip(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn clk_sys_xosc(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_clk_sys_xosc(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Enabled0(pub u32);

impl Enabled0 {
    pub const fn clk_sys_clocks(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn clk_sys_accessctrl(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn clk_adc(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn clk_sys_adc(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn clk_sys_bootram(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn clk_sys_busctrl(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn clk_sys_busfabric(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn clk_sys_dma(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn clk_sys_glitch_detector(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn clk_hstx(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn clk_sys_hstx(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn clk_sys_i2c0(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn clk_sys_i2c1(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn clk_sys_io(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn clk_sys_jtag(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn clk_ref_otp(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn clk_sys_otp(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn clk_sys_pads(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn clk_sys_pio0(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn clk_sys_pio1(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn clk_sys_pio2(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn clk_sys_pll_sys(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn clk_sys_pll_usb(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn clk_ref_powman(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn clk_sys_powman(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn clk_sys_pwm(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn clk_sys_resets(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn clk_sys_rom(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn clk_sys_rosc(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn clk_sys_psm(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn clk_sys_sha256(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn clk_sys_sio(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Enabled1(pub u32);

impl Enabled1 {
    pub const fn clk_peri_spi0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn clk_sys_spi0(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn clk_peri_spi1(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn clk_sys_spi1(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn clk_sys_sram0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn clk_sys_sram1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn clk_sys_sram2(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn clk_sys_sram3(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn clk_sys_sram4(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn clk_sys_sram5(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn clk_sys_sram6(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn clk_sys_sram7(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn clk_sys_sram8(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn clk_sys_sram9(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn clk_sys_syscfg(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn clk_sys_sysinfo(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn clk_sys_tbman(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn clk_ref_ticks(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn clk_sys_ticks(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn clk_sys_timer0(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn clk_sys_timer1(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn clk_sys_trng(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn clk_peri_uart0(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn clk_sys_uart0(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn clk_peri_uart1(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn clk_sys_uart1(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn clk_sys_usbctrl(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn clk_usb(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn clk_sys_watchdog(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn clk_sys_xip(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn clk_sys_xosc(self) -> bool { get(self.0, 30, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr(pub u32);

impl Intr {
    pub const fn clk_sys_resus(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Inte(pub u32);

impl Inte {
    pub const fn clk_sys_resus(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_sys_resus(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intf(pub u32);

impl Intf {
    pub const fn clk_sys_resus(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_sys_resus(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ints(pub u32);

impl Ints {
    pub const fn clk_sys_resus(self) -> bool { get(self.0, 0, 1) != 0 }
}

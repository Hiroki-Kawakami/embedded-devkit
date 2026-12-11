/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Accessctrl {
    address: usize,
}

impl Accessctrl {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn lock(self) -> Reg<Lock, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn force_core_ns(self) -> Reg<ForceCoreNs, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn cfgreset(self) -> Reg<Cfgreset, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn gpio_nsmask0(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn gpio_nsmask1(self) -> Reg<GpioNsmask1, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn rom(self) -> Reg<Rom, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn xip_main(self) -> Reg<XipMain, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn sram(self, n: usize) -> Reg<Sram, RW> { assert!(n < 10); unsafe { Reg::new(self.address + 0x1c + n * 0x4) } }
    pub const fn dma(self) -> Reg<Dma, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn usbctrl(self) -> Reg<Usbctrl, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn pio(self, n: usize) -> Reg<Pio, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x4c + n * 0x4) } }
    pub const fn coresight_trace(self) -> Reg<CoresightTrace, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn coresight_periph(self) -> Reg<CoresightPeriph, RW> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn sysinfo(self) -> Reg<Sysinfo, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn resets(self) -> Reg<Resets, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn io_bank(self, n: usize) -> Reg<IoBank, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x68 + n * 0x4) } }
    pub const fn pads_bank0(self) -> Reg<PadsBank0, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn pads_qspi(self) -> Reg<PadsQspi, RW> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn busctrl(self) -> Reg<Busctrl, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn adc(self) -> Reg<Adc, RW> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn hstx(self) -> Reg<Hstx, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn i2c(self, n: usize) -> Reg<I2c, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x84 + n * 0x4) } }
    pub const fn pwm(self) -> Reg<Pwm, RW> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn spi(self, n: usize) -> Reg<Spi, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x90 + n * 0x4) } }
    pub const fn timer(self, n: usize) -> Reg<Timer, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x98 + n * 0x4) } }
    pub const fn uart(self, n: usize) -> Reg<Uart, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xa0 + n * 0x4) } }
    pub const fn otp(self) -> Reg<Otp, RW> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn tbman(self) -> Reg<Tbman, RW> { unsafe { Reg::new(self.address + 0xac) } }
    pub const fn powman(self) -> Reg<Powman, RW> { unsafe { Reg::new(self.address + 0xb0) } }
    pub const fn trng(self) -> Reg<Trng, RW> { unsafe { Reg::new(self.address + 0xb4) } }
    pub const fn sha256(self) -> Reg<Sha256, RW> { unsafe { Reg::new(self.address + 0xb8) } }
    pub const fn syscfg(self) -> Reg<Syscfg, RW> { unsafe { Reg::new(self.address + 0xbc) } }
    pub const fn clocks(self) -> Reg<Clocks, RW> { unsafe { Reg::new(self.address + 0xc0) } }
    pub const fn xosc(self) -> Reg<Xosc, RW> { unsafe { Reg::new(self.address + 0xc4) } }
    pub const fn rosc(self) -> Reg<Rosc, RW> { unsafe { Reg::new(self.address + 0xc8) } }
    pub const fn pll_sys(self) -> Reg<PllSys, RW> { unsafe { Reg::new(self.address + 0xcc) } }
    pub const fn pll_usb(self) -> Reg<PllUsb, RW> { unsafe { Reg::new(self.address + 0xd0) } }
    pub const fn ticks(self) -> Reg<Ticks, RW> { unsafe { Reg::new(self.address + 0xd4) } }
    pub const fn watchdog(self) -> Reg<Watchdog, RW> { unsafe { Reg::new(self.address + 0xd8) } }
    pub const fn psm(self) -> Reg<Psm, RW> { unsafe { Reg::new(self.address + 0xdc) } }
    pub const fn xip_ctrl(self) -> Reg<XipCtrl, RW> { unsafe { Reg::new(self.address + 0xe0) } }
    pub const fn xip_qmi(self) -> Reg<XipQmi, RW> { unsafe { Reg::new(self.address + 0xe4) } }
    pub const fn xip_aux(self) -> Reg<XipAux, RW> { unsafe { Reg::new(self.address + 0xe8) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Lock(pub u32);

impl Lock {
    pub const fn core0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn debug(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_debug(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ForceCoreNs(pub u32);

impl ForceCoreNs {
    pub const fn core1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cfgreset(pub u32);

impl Cfgreset {
    pub const fn cfgreset(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cfgreset(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioNsmask1(pub u32);

impl GpioNsmask1 {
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
pub struct Rom(pub u32);

impl Rom {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct XipMain(pub u32);

impl XipMain {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Sram(pub u32);

impl Sram {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dma(pub u32);

impl Dma {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Usbctrl(pub u32);

impl Usbctrl {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pio(pub u32);

impl Pio {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoresightTrace(pub u32);

impl CoresightTrace {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoresightPeriph(pub u32);

impl CoresightPeriph {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Sysinfo(pub u32);

impl Sysinfo {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Resets(pub u32);

impl Resets {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IoBank(pub u32);

impl IoBank {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PadsBank0(pub u32);

impl PadsBank0 {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PadsQspi(pub u32);

impl PadsQspi {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Busctrl(pub u32);

impl Busctrl {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Adc(pub u32);

impl Adc {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Hstx(pub u32);

impl Hstx {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct I2c(pub u32);

impl I2c {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pwm(pub u32);

impl Pwm {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Spi(pub u32);

impl Spi {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Timer(pub u32);

impl Timer {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Uart(pub u32);

impl Uart {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Otp(pub u32);

impl Otp {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Tbman(pub u32);

impl Tbman {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Powman(pub u32);

impl Powman {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Trng(pub u32);

impl Trng {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Sha256(pub u32);

impl Sha256 {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Syscfg(pub u32);

impl Syscfg {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Clocks(pub u32);

impl Clocks {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Xosc(pub u32);

impl Xosc {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Rosc(pub u32);

impl Rosc {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PllSys(pub u32);

impl PllSys {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PllUsb(pub u32);

impl PllUsb {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ticks(pub u32);

impl Ticks {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Watchdog(pub u32);

impl Watchdog {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Psm(pub u32);

impl Psm {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct XipCtrl(pub u32);

impl XipCtrl {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct XipQmi(pub u32);

impl XipQmi {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct XipAux(pub u32);

impl XipAux {
    pub const fn nsu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nsu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn nsp(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_nsp(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn su(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_su(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn core0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_core0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn core1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_core1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dbg(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dbg(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Resets {
    address: usize,
}

impl Resets {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn reset(self) -> Reg<Reset, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn wdsel(self) -> Reg<Wdsel, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn reset_done(self) -> Reg<ResetDone, R> { unsafe { Reg::new(self.address + 0x8) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Reset(pub u32);

impl Reset {
    pub const fn adc(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_adc(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn busctrl(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_busctrl(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn hstx(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_hstx(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn i2c0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_i2c0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn i2c1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_i2c1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn io_bank0(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_io_bank0(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn io_qspi(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_io_qspi(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn jtag(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_jtag(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn pads_bank0(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_pads_bank0(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn pads_qspi(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_pads_qspi(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn pio0(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_pio0(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn pio1(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_pio1(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn pio2(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_pio2(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn pll_sys(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_pll_sys(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn pll_usb(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_pll_usb(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn pwm(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_pwm(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn sha256(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_sha256(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn spi0(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_spi0(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn spi1(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_spi1(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn syscfg(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_syscfg(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn sysinfo(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_sysinfo(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn tbman(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_tbman(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn timer0(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_timer0(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn timer1(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_timer1(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn trng(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_trng(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn uart0(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_uart0(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn uart1(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_uart1(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn usbctrl(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_usbctrl(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Wdsel(pub u32);

impl Wdsel {
    pub const fn adc(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_adc(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn busctrl(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_busctrl(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn dma(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_dma(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn hstx(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_hstx(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn i2c0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_i2c0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn i2c1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_i2c1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn io_bank0(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_io_bank0(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn io_qspi(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_io_qspi(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn jtag(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_jtag(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn pads_bank0(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_pads_bank0(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn pads_qspi(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_pads_qspi(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn pio0(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_pio0(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn pio1(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_pio1(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn pio2(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_pio2(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn pll_sys(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_pll_sys(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn pll_usb(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_pll_usb(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn pwm(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_pwm(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn sha256(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_sha256(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn spi0(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_spi0(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn spi1(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_spi1(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn syscfg(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_syscfg(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn sysinfo(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_sysinfo(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn tbman(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_tbman(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn timer0(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_timer0(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn timer1(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_timer1(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn trng(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_trng(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn uart0(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_uart0(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn uart1(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_uart1(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn usbctrl(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_usbctrl(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ResetDone(pub u32);

impl ResetDone {
    pub const fn adc(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn busctrl(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn dma(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn hstx(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn i2c0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn i2c1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn io_bank0(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn io_qspi(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn jtag(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn pads_bank0(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn pads_qspi(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn pio0(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn pio1(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn pio2(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn pll_sys(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn pll_usb(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn pwm(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn sha256(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn spi0(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn spi1(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn syscfg(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn sysinfo(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn tbman(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn timer0(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn timer1(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn trng(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn uart0(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn uart1(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn usbctrl(self) -> bool { get(self.0, 28, 1) != 0 }
}

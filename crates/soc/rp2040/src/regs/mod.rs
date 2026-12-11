/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the RP2040, as RP2040.svd of pico-sdk 2.3.1 describes them.
 */

#[rustfmt::skip]
pub mod adc;
#[rustfmt::skip]
pub mod busctrl;
#[rustfmt::skip]
pub mod clocks;
#[rustfmt::skip]
pub mod dma;
#[rustfmt::skip]
pub mod i2c;
#[rustfmt::skip]
pub mod io_bank0;
#[rustfmt::skip]
pub mod io_qspi;
#[rustfmt::skip]
pub mod irq;
#[rustfmt::skip]
pub mod pads_bank0;
#[rustfmt::skip]
pub mod pads_qspi;
#[rustfmt::skip]
pub mod pio;
#[rustfmt::skip]
pub mod pll;
#[rustfmt::skip]
pub mod ppb;
#[rustfmt::skip]
pub mod psm;
#[rustfmt::skip]
pub mod pwm;
#[rustfmt::skip]
pub mod resets;
#[rustfmt::skip]
pub mod rosc;
#[rustfmt::skip]
pub mod rtc;
#[rustfmt::skip]
pub mod sio;
#[rustfmt::skip]
pub mod spi;
#[rustfmt::skip]
pub mod ssi;
#[rustfmt::skip]
pub mod syscfg;
#[rustfmt::skip]
pub mod sysinfo;
#[rustfmt::skip]
pub mod tbman;
#[rustfmt::skip]
pub mod timer;
#[rustfmt::skip]
pub mod uart;
#[rustfmt::skip]
pub mod usb;
#[rustfmt::skip]
pub mod usb_device_dpram;
#[rustfmt::skip]
pub mod vreg_and_chip_reset;
#[rustfmt::skip]
pub mod watchdog;
#[rustfmt::skip]
pub mod xip_ctrl;
#[rustfmt::skip]
pub mod xosc;

pub const ADC: adc::Adc = unsafe { adc::Adc::new(0x4004_c000) };
pub const BUSCTRL: busctrl::Busctrl = unsafe { busctrl::Busctrl::new(0x4003_0000) };
pub const CLOCKS: clocks::Clocks = unsafe { clocks::Clocks::new(0x4000_8000) };
pub const DMA: dma::Dma = unsafe { dma::Dma::new(0x5000_0000) };
pub const I2C0: i2c::I2c = unsafe { i2c::I2c::new(0x4004_4000) };
pub const I2C1: i2c::I2c = unsafe { i2c::I2c::new(0x4004_8000) };
pub const IO_BANK0: io_bank0::IoBank0 = unsafe { io_bank0::IoBank0::new(0x4001_4000) };
pub const IO_QSPI: io_qspi::IoQspi = unsafe { io_qspi::IoQspi::new(0x4001_8000) };
pub const PADS_BANK0: pads_bank0::PadsBank0 = unsafe { pads_bank0::PadsBank0::new(0x4001_c000) };
pub const PADS_QSPI: pads_qspi::PadsQspi = unsafe { pads_qspi::PadsQspi::new(0x4002_0000) };
pub const PIO0: pio::Pio = unsafe { pio::Pio::new(0x5020_0000) };
pub const PIO1: pio::Pio = unsafe { pio::Pio::new(0x5030_0000) };
pub const PLL_SYS: pll::Pll = unsafe { pll::Pll::new(0x4002_8000) };
pub const PLL_USB: pll::Pll = unsafe { pll::Pll::new(0x4002_c000) };
pub const PPB: ppb::Ppb = unsafe { ppb::Ppb::new(0xe000_0000) };
pub const PSM: psm::Psm = unsafe { psm::Psm::new(0x4001_0000) };
pub const PWM: pwm::Pwm = unsafe { pwm::Pwm::new(0x4005_0000) };
pub const RESETS: resets::Resets = unsafe { resets::Resets::new(0x4000_c000) };
pub const ROSC: rosc::Rosc = unsafe { rosc::Rosc::new(0x4006_0000) };
pub const RTC: rtc::Rtc = unsafe { rtc::Rtc::new(0x4005_c000) };
pub const SIO: sio::Sio = unsafe { sio::Sio::new(0xd000_0000) };
pub const SPI0: spi::Spi = unsafe { spi::Spi::new(0x4003_c000) };
pub const SPI1: spi::Spi = unsafe { spi::Spi::new(0x4004_0000) };
pub const SSI: ssi::Ssi = unsafe { ssi::Ssi::new(0x1800_0000) };
pub const SYSCFG: syscfg::Syscfg = unsafe { syscfg::Syscfg::new(0x4000_4000) };
pub const SYSINFO: sysinfo::Sysinfo = unsafe { sysinfo::Sysinfo::new(0x4000_0000) };
pub const TBMAN: tbman::Tbman = unsafe { tbman::Tbman::new(0x4006_c000) };
pub const TIMER: timer::Timer = unsafe { timer::Timer::new(0x4005_4000) };
pub const UART0: uart::Uart = unsafe { uart::Uart::new(0x4003_4000) };
pub const UART1: uart::Uart = unsafe { uart::Uart::new(0x4003_8000) };
pub const USB: usb::Usb = unsafe { usb::Usb::new(0x5011_0000) };
pub const USB_DEVICE_DPRAM: usb_device_dpram::UsbDeviceDpram = unsafe { usb_device_dpram::UsbDeviceDpram::new(0x5010_0000) };
pub const VREG_AND_CHIP_RESET: vreg_and_chip_reset::VregAndChipReset = unsafe { vreg_and_chip_reset::VregAndChipReset::new(0x4006_4000) };
pub const WATCHDOG: watchdog::Watchdog = unsafe { watchdog::Watchdog::new(0x4005_8000) };
pub const XIP_CTRL: xip_ctrl::XipCtrl = unsafe { xip_ctrl::XipCtrl::new(0x1400_0000) };
pub const XOSC: xosc::Xosc = unsafe { xosc::Xosc::new(0x4002_4000) };

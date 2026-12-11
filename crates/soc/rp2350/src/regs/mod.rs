/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the RP2350, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

#[rustfmt::skip]
pub mod accessctrl;
#[rustfmt::skip]
pub mod adc;
#[rustfmt::skip]
pub mod bootram;
#[rustfmt::skip]
pub mod busctrl;
#[rustfmt::skip]
pub mod clocks;
#[rustfmt::skip]
pub mod coresight_trace;
#[rustfmt::skip]
pub mod dma;
#[rustfmt::skip]
pub mod eppb;
#[rustfmt::skip]
pub mod glitch_detector;
#[rustfmt::skip]
pub mod hstx_ctrl;
#[rustfmt::skip]
pub mod hstx_fifo;
#[rustfmt::skip]
pub mod io_bank0;
#[rustfmt::skip]
pub mod io_qspi;
#[rustfmt::skip]
pub mod irq;
#[rustfmt::skip]
pub mod otp_data;
#[rustfmt::skip]
pub mod otp_data_raw;
#[rustfmt::skip]
pub mod pads_bank0;
#[rustfmt::skip]
pub mod pads_qspi;
#[rustfmt::skip]
pub mod pio;
#[rustfmt::skip]
pub mod pll;
#[rustfmt::skip]
pub mod powman;
#[rustfmt::skip]
pub mod psm;
#[rustfmt::skip]
pub mod pwm;
#[rustfmt::skip]
pub mod qmi;
#[rustfmt::skip]
pub mod resets;
#[rustfmt::skip]
pub mod rosc;
#[rustfmt::skip]
pub mod sha256;
#[rustfmt::skip]
pub mod sio;
#[rustfmt::skip]
pub mod syscfg;
#[rustfmt::skip]
pub mod sysinfo;
#[rustfmt::skip]
pub mod tbman;
#[rustfmt::skip]
pub mod ticks;
#[rustfmt::skip]
pub mod timer;
#[rustfmt::skip]
pub mod usb;
#[rustfmt::skip]
pub mod usb_device_dpram;
#[rustfmt::skip]
pub mod watchdog;
#[rustfmt::skip]
pub mod xip_aux;
#[rustfmt::skip]
pub mod xip_ctrl;
#[rustfmt::skip]
pub mod xosc;

pub const ACCESSCTRL: accessctrl::Accessctrl = unsafe { accessctrl::Accessctrl::new(0x4006_0000) };
pub const ADC: adc::Adc = unsafe { adc::Adc::new(0x400a_0000) };
pub const BOOTRAM: bootram::Bootram = unsafe { bootram::Bootram::new(0x400e_0000) };
pub const BUSCTRL: busctrl::Busctrl = unsafe { busctrl::Busctrl::new(0x4006_8000) };
pub const CLOCKS: clocks::Clocks = unsafe { clocks::Clocks::new(0x4001_0000) };
pub const CORESIGHT_TRACE: coresight_trace::CoresightTrace = unsafe { coresight_trace::CoresightTrace::new(0x5070_0000) };
pub const DMA: dma::Dma = unsafe { dma::Dma::new(0x5000_0000) };
pub const EPPB: eppb::Eppb = unsafe { eppb::Eppb::new(0xe008_0000) };
pub const GLITCH_DETECTOR: glitch_detector::GlitchDetector = unsafe { glitch_detector::GlitchDetector::new(0x4015_8000) };
pub const HSTX_CTRL: hstx_ctrl::HstxCtrl = unsafe { hstx_ctrl::HstxCtrl::new(0x400c_0000) };
pub const HSTX_FIFO: hstx_fifo::HstxFifo = unsafe { hstx_fifo::HstxFifo::new(0x5060_0000) };
pub const IO_BANK0: io_bank0::IoBank0 = unsafe { io_bank0::IoBank0::new(0x4002_8000) };
pub const IO_QSPI: io_qspi::IoQspi = unsafe { io_qspi::IoQspi::new(0x4003_0000) };
pub const OTP_DATA: otp_data::OtpData = unsafe { otp_data::OtpData::new(0x4013_0000) };
pub const OTP_DATA_RAW: otp_data_raw::OtpDataRaw = unsafe { otp_data_raw::OtpDataRaw::new(0x4013_4000) };
pub const PADS_BANK0: pads_bank0::PadsBank0 = unsafe { pads_bank0::PadsBank0::new(0x4003_8000) };
pub const PADS_QSPI: pads_qspi::PadsQspi = unsafe { pads_qspi::PadsQspi::new(0x4004_0000) };
pub const PIO0: pio::Pio = unsafe { pio::Pio::new(0x5020_0000) };
pub const PIO1: pio::Pio = unsafe { pio::Pio::new(0x5030_0000) };
pub const PIO2: pio::Pio = unsafe { pio::Pio::new(0x5040_0000) };
pub const PLL_SYS: pll::Pll = unsafe { pll::Pll::new(0x4005_0000) };
pub const PLL_USB: pll::Pll = unsafe { pll::Pll::new(0x4005_8000) };
pub const POWMAN: powman::Powman = unsafe { powman::Powman::new(0x4010_0000) };
pub const PSM: psm::Psm = unsafe { psm::Psm::new(0x4001_8000) };
pub const PWM: pwm::Pwm = unsafe { pwm::Pwm::new(0x400a_8000) };
pub const QMI: qmi::Qmi = unsafe { qmi::Qmi::new(0x400d_0000) };
pub const RESETS: resets::Resets = unsafe { resets::Resets::new(0x4002_0000) };
pub const ROSC: rosc::Rosc = unsafe { rosc::Rosc::new(0x400e_8000) };
pub const SHA256: sha256::Sha256 = unsafe { sha256::Sha256::new(0x400f_8000) };
pub const SIO: sio::Sio = unsafe { sio::Sio::new(0xd000_0000) };
pub const SIO_NS: sio::Sio = unsafe { sio::Sio::new(0xd002_0000) };
pub const SYSCFG: syscfg::Syscfg = unsafe { syscfg::Syscfg::new(0x4000_8000) };
pub const SYSINFO: sysinfo::Sysinfo = unsafe { sysinfo::Sysinfo::new(0x4000_0000) };
pub const TBMAN: tbman::Tbman = unsafe { tbman::Tbman::new(0x4016_0000) };
pub const TICKS: ticks::Ticks = unsafe { ticks::Ticks::new(0x4010_8000) };
pub const TIMER0: timer::Timer = unsafe { timer::Timer::new(0x400b_0000) };
pub const TIMER1: timer::Timer = unsafe { timer::Timer::new(0x400b_8000) };
pub const USB: usb::Usb = unsafe { usb::Usb::new(0x5011_0000) };
pub const USB_DEVICE_DPRAM: usb_device_dpram::UsbDeviceDpram = unsafe { usb_device_dpram::UsbDeviceDpram::new(0x5010_0000) };
pub const WATCHDOG: watchdog::Watchdog = unsafe { watchdog::Watchdog::new(0x400d_8000) };
pub const XIP_AUX: xip_aux::XipAux = unsafe { xip_aux::XipAux::new(0x5050_0000) };
pub const XIP_CTRL: xip_ctrl::XipCtrl = unsafe { xip_ctrl::XipCtrl::new(0x400c_8000) };
pub const XOSC: xosc::Xosc = unsafe { xosc::Xosc::new(0x4004_8000) };

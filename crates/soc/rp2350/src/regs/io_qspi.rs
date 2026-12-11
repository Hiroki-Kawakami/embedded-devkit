/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct IoQspi {
    address: usize,
}

impl IoQspi {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn usbphy_dp_status(self) -> Reg<UsbphyDpStatus, R> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn usbphy_dp_ctrl(self) -> Reg<UsbphyDpCtrl, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn usbphy_dm_status(self) -> Reg<UsbphyDmStatus, R> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn usbphy_dm_ctrl(self) -> Reg<UsbphyDmCtrl, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn gpio_qspi_sclk_status(self) -> Reg<GpioQspiSclkStatus, R> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn gpio_qspi_sclk_ctrl(self) -> Reg<GpioQspiSclkCtrl, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn gpio_qspi_ss_status(self) -> Reg<GpioQspiSsStatus, R> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn gpio_qspi_ss_ctrl(self) -> Reg<GpioQspiSsCtrl, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn gpio_qspi_sd_status(self, n: usize) -> Reg<GpioQspiSdStatus, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x20 + n * 0x8) } }
    pub const fn gpio_qspi_sd_ctrl(self, n: usize) -> Reg<GpioQspiSdCtrl, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x24 + n * 0x8) } }
    pub const fn irqsummary_proc_secure(self, n: usize) -> Reg<IrqsummaryProcSecure, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x200 + n * 0x8) } }
    pub const fn irqsummary_proc_nonsecure(self, n: usize) -> Reg<IrqsummaryProcNonsecure, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x204 + n * 0x8) } }
    pub const fn irqsummary_dormant_wake_secure(self) -> Reg<IrqsummaryDormantWakeSecure, R> { unsafe { Reg::new(self.address + 0x210) } }
    pub const fn irqsummary_dormant_wake_nonsecure(self) -> Reg<IrqsummaryDormantWakeNonsecure, R> { unsafe { Reg::new(self.address + 0x214) } }
    pub const fn intr(self) -> Reg<Intr, RW> { unsafe { Reg::new(self.address + 0x218) } }
    pub const fn proc_inte(self, n: usize) -> Reg<ProcInte, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x21c + n * 0xc) } }
    pub const fn proc_intf(self, n: usize) -> Reg<ProcIntf, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x220 + n * 0xc) } }
    pub const fn proc_ints(self, n: usize) -> Reg<ProcInts, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x224 + n * 0xc) } }
    pub const fn dormant_wake_inte(self) -> Reg<DormantWakeInte, RW> { unsafe { Reg::new(self.address + 0x234) } }
    pub const fn dormant_wake_intf(self) -> Reg<DormantWakeIntf, RW> { unsafe { Reg::new(self.address + 0x238) } }
    pub const fn dormant_wake_ints(self) -> Reg<DormantWakeInts, R> { unsafe { Reg::new(self.address + 0x23c) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbphyDpStatus(pub u32);

impl UsbphyDpStatus {
    pub const fn outtopad(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn oetopad(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn infrompad(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn irqtoproc(self) -> bool { get(self.0, 26, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbphyDpCtrl(pub u32);

impl UsbphyDpCtrl {
    pub const fn funcsel(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_funcsel(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn outover(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_outover(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn oeover(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_oeover(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn inover(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_inover(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn irqover(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_irqover(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbphyDmStatus(pub u32);

impl UsbphyDmStatus {
    pub const fn outtopad(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn oetopad(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn infrompad(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn irqtoproc(self) -> bool { get(self.0, 26, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbphyDmCtrl(pub u32);

impl UsbphyDmCtrl {
    pub const fn funcsel(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_funcsel(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn outover(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_outover(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn oeover(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_oeover(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn inover(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_inover(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn irqover(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_irqover(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioQspiSclkStatus(pub u32);

impl GpioQspiSclkStatus {
    pub const fn outtopad(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn oetopad(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn infrompad(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn irqtoproc(self) -> bool { get(self.0, 26, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioQspiSclkCtrl(pub u32);

impl GpioQspiSclkCtrl {
    pub const fn funcsel(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_funcsel(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn outover(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_outover(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn oeover(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_oeover(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn inover(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_inover(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn irqover(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_irqover(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioQspiSsStatus(pub u32);

impl GpioQspiSsStatus {
    pub const fn outtopad(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn oetopad(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn infrompad(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn irqtoproc(self) -> bool { get(self.0, 26, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioQspiSsCtrl(pub u32);

impl GpioQspiSsCtrl {
    pub const fn funcsel(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_funcsel(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn outover(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_outover(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn oeover(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_oeover(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn inover(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_inover(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn irqover(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_irqover(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioQspiSdStatus(pub u32);

impl GpioQspiSdStatus {
    pub const fn outtopad(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn oetopad(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn infrompad(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn irqtoproc(self) -> bool { get(self.0, 26, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioQspiSdCtrl(pub u32);

impl GpioQspiSdCtrl {
    pub const fn funcsel(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_funcsel(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn outover(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_outover(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn oeover(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_oeover(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn inover(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_inover(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn irqover(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_irqover(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqsummaryProcSecure(pub u32);

impl IrqsummaryProcSecure {
    pub const fn usbphy_dp(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn usbphy_dm(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio_qspi_sclk(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio_qspi_ss(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio_qspi_sd0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio_qspi_sd1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio_qspi_sd2(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio_qspi_sd3(self) -> bool { get(self.0, 7, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqsummaryProcNonsecure(pub u32);

impl IrqsummaryProcNonsecure {
    pub const fn usbphy_dp(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn usbphy_dm(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio_qspi_sclk(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio_qspi_ss(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio_qspi_sd0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio_qspi_sd1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio_qspi_sd2(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio_qspi_sd3(self) -> bool { get(self.0, 7, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqsummaryDormantWakeSecure(pub u32);

impl IrqsummaryDormantWakeSecure {
    pub const fn usbphy_dp(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn usbphy_dm(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio_qspi_sclk(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio_qspi_ss(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio_qspi_sd0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio_qspi_sd1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio_qspi_sd2(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio_qspi_sd3(self) -> bool { get(self.0, 7, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqsummaryDormantWakeNonsecure(pub u32);

impl IrqsummaryDormantWakeNonsecure {
    pub const fn usbphy_dp(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn usbphy_dm(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio_qspi_sclk(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio_qspi_ss(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio_qspi_sd0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio_qspi_sd1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio_qspi_sd2(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio_qspi_sd3(self) -> bool { get(self.0, 7, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr(pub u32);

impl Intr {
    pub const fn usbphy_dp_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn usbphy_dp_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn usbphy_dp_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_usbphy_dp_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn usbphy_dp_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_usbphy_dp_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn usbphy_dm_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn usbphy_dm_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn usbphy_dm_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_usbphy_dm_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn usbphy_dm_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_usbphy_dm_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio_qspi_sclk_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio_qspi_sclk_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio_qspi_sclk_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio_qspi_sclk_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio_qspi_sclk_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio_qspi_sclk_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio_qspi_ss_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio_qspi_ss_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio_qspi_ss_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio_qspi_ss_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio_qspi_ss_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio_qspi_ss_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio_qspi_sd0_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio_qspi_sd0_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio_qspi_sd0_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio_qspi_sd0_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio_qspi_sd0_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio_qspi_sd0_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio_qspi_sd1_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio_qspi_sd1_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio_qspi_sd1_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio_qspi_sd1_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio_qspi_sd1_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio_qspi_sd1_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio_qspi_sd2_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio_qspi_sd2_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio_qspi_sd2_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio_qspi_sd2_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio_qspi_sd2_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio_qspi_sd2_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio_qspi_sd3_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio_qspi_sd3_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio_qspi_sd3_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio_qspi_sd3_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio_qspi_sd3_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio_qspi_sd3_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcInte(pub u32);

impl ProcInte {
    pub const fn usbphy_dp_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_usbphy_dp_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn usbphy_dp_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_usbphy_dp_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn usbphy_dp_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_usbphy_dp_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn usbphy_dp_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_usbphy_dp_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn usbphy_dm_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_usbphy_dm_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn usbphy_dm_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_usbphy_dm_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn usbphy_dm_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_usbphy_dm_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn usbphy_dm_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_usbphy_dm_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio_qspi_sclk_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio_qspi_sclk_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio_qspi_sclk_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio_qspi_sclk_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio_qspi_sclk_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio_qspi_sclk_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio_qspi_sclk_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio_qspi_sclk_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio_qspi_ss_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio_qspi_ss_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio_qspi_ss_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio_qspi_ss_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio_qspi_ss_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio_qspi_ss_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio_qspi_ss_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio_qspi_ss_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio_qspi_sd0_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio_qspi_sd0_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio_qspi_sd0_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio_qspi_sd0_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio_qspi_sd0_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio_qspi_sd0_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio_qspi_sd0_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio_qspi_sd0_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio_qspi_sd1_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio_qspi_sd1_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio_qspi_sd1_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio_qspi_sd1_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio_qspi_sd1_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio_qspi_sd1_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio_qspi_sd1_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio_qspi_sd1_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio_qspi_sd2_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio_qspi_sd2_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio_qspi_sd2_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio_qspi_sd2_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio_qspi_sd2_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio_qspi_sd2_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio_qspi_sd2_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio_qspi_sd2_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio_qspi_sd3_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio_qspi_sd3_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio_qspi_sd3_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio_qspi_sd3_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio_qspi_sd3_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio_qspi_sd3_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio_qspi_sd3_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio_qspi_sd3_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcIntf(pub u32);

impl ProcIntf {
    pub const fn usbphy_dp_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_usbphy_dp_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn usbphy_dp_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_usbphy_dp_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn usbphy_dp_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_usbphy_dp_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn usbphy_dp_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_usbphy_dp_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn usbphy_dm_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_usbphy_dm_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn usbphy_dm_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_usbphy_dm_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn usbphy_dm_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_usbphy_dm_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn usbphy_dm_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_usbphy_dm_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio_qspi_sclk_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio_qspi_sclk_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio_qspi_sclk_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio_qspi_sclk_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio_qspi_sclk_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio_qspi_sclk_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio_qspi_sclk_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio_qspi_sclk_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio_qspi_ss_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio_qspi_ss_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio_qspi_ss_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio_qspi_ss_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio_qspi_ss_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio_qspi_ss_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio_qspi_ss_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio_qspi_ss_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio_qspi_sd0_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio_qspi_sd0_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio_qspi_sd0_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio_qspi_sd0_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio_qspi_sd0_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio_qspi_sd0_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio_qspi_sd0_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio_qspi_sd0_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio_qspi_sd1_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio_qspi_sd1_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio_qspi_sd1_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio_qspi_sd1_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio_qspi_sd1_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio_qspi_sd1_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio_qspi_sd1_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio_qspi_sd1_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio_qspi_sd2_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio_qspi_sd2_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio_qspi_sd2_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio_qspi_sd2_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio_qspi_sd2_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio_qspi_sd2_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio_qspi_sd2_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio_qspi_sd2_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio_qspi_sd3_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio_qspi_sd3_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio_qspi_sd3_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio_qspi_sd3_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio_qspi_sd3_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio_qspi_sd3_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio_qspi_sd3_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio_qspi_sd3_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcInts(pub u32);

impl ProcInts {
    pub const fn usbphy_dp_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn usbphy_dp_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn usbphy_dp_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn usbphy_dp_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn usbphy_dm_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn usbphy_dm_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn usbphy_dm_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn usbphy_dm_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio_qspi_sclk_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio_qspi_sclk_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio_qspi_sclk_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio_qspi_sclk_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio_qspi_ss_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio_qspi_ss_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio_qspi_ss_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio_qspi_ss_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn gpio_qspi_sd0_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio_qspi_sd0_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio_qspi_sd0_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn gpio_qspi_sd0_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn gpio_qspi_sd1_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio_qspi_sd1_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio_qspi_sd1_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn gpio_qspi_sd1_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn gpio_qspi_sd2_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio_qspi_sd2_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio_qspi_sd2_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn gpio_qspi_sd2_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn gpio_qspi_sd3_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio_qspi_sd3_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio_qspi_sd3_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn gpio_qspi_sd3_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeInte(pub u32);

impl DormantWakeInte {
    pub const fn usbphy_dp_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_usbphy_dp_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn usbphy_dp_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_usbphy_dp_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn usbphy_dp_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_usbphy_dp_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn usbphy_dp_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_usbphy_dp_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn usbphy_dm_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_usbphy_dm_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn usbphy_dm_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_usbphy_dm_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn usbphy_dm_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_usbphy_dm_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn usbphy_dm_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_usbphy_dm_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio_qspi_sclk_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio_qspi_sclk_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio_qspi_sclk_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio_qspi_sclk_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio_qspi_sclk_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio_qspi_sclk_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio_qspi_sclk_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio_qspi_sclk_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio_qspi_ss_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio_qspi_ss_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio_qspi_ss_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio_qspi_ss_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio_qspi_ss_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio_qspi_ss_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio_qspi_ss_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio_qspi_ss_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio_qspi_sd0_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio_qspi_sd0_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio_qspi_sd0_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio_qspi_sd0_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio_qspi_sd0_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio_qspi_sd0_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio_qspi_sd0_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio_qspi_sd0_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio_qspi_sd1_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio_qspi_sd1_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio_qspi_sd1_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio_qspi_sd1_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio_qspi_sd1_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio_qspi_sd1_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio_qspi_sd1_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio_qspi_sd1_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio_qspi_sd2_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio_qspi_sd2_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio_qspi_sd2_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio_qspi_sd2_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio_qspi_sd2_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio_qspi_sd2_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio_qspi_sd2_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio_qspi_sd2_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio_qspi_sd3_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio_qspi_sd3_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio_qspi_sd3_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio_qspi_sd3_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio_qspi_sd3_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio_qspi_sd3_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio_qspi_sd3_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio_qspi_sd3_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeIntf(pub u32);

impl DormantWakeIntf {
    pub const fn usbphy_dp_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_usbphy_dp_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn usbphy_dp_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_usbphy_dp_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn usbphy_dp_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_usbphy_dp_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn usbphy_dp_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_usbphy_dp_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn usbphy_dm_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_usbphy_dm_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn usbphy_dm_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_usbphy_dm_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn usbphy_dm_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_usbphy_dm_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn usbphy_dm_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_usbphy_dm_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio_qspi_sclk_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio_qspi_sclk_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio_qspi_sclk_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio_qspi_sclk_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio_qspi_sclk_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio_qspi_sclk_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio_qspi_sclk_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio_qspi_sclk_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio_qspi_ss_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio_qspi_ss_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio_qspi_ss_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio_qspi_ss_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio_qspi_ss_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio_qspi_ss_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio_qspi_ss_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio_qspi_ss_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio_qspi_sd0_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio_qspi_sd0_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio_qspi_sd0_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio_qspi_sd0_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio_qspi_sd0_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio_qspi_sd0_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio_qspi_sd0_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio_qspi_sd0_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio_qspi_sd1_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio_qspi_sd1_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio_qspi_sd1_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio_qspi_sd1_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio_qspi_sd1_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio_qspi_sd1_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio_qspi_sd1_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio_qspi_sd1_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio_qspi_sd2_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio_qspi_sd2_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio_qspi_sd2_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio_qspi_sd2_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio_qspi_sd2_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio_qspi_sd2_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio_qspi_sd2_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio_qspi_sd2_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio_qspi_sd3_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio_qspi_sd3_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio_qspi_sd3_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio_qspi_sd3_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio_qspi_sd3_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio_qspi_sd3_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio_qspi_sd3_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio_qspi_sd3_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeInts(pub u32);

impl DormantWakeInts {
    pub const fn usbphy_dp_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn usbphy_dp_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn usbphy_dp_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn usbphy_dp_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn usbphy_dm_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn usbphy_dm_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn usbphy_dm_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn usbphy_dm_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio_qspi_sclk_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio_qspi_sclk_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio_qspi_sclk_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio_qspi_sclk_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio_qspi_ss_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio_qspi_ss_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio_qspi_ss_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio_qspi_ss_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn gpio_qspi_sd0_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio_qspi_sd0_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio_qspi_sd0_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn gpio_qspi_sd0_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn gpio_qspi_sd1_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio_qspi_sd1_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio_qspi_sd1_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn gpio_qspi_sd1_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn gpio_qspi_sd2_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio_qspi_sd2_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio_qspi_sd2_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn gpio_qspi_sd2_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn gpio_qspi_sd3_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio_qspi_sd3_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio_qspi_sd3_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn gpio_qspi_sd3_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
}

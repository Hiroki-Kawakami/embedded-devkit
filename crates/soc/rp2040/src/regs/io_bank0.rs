/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2040.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct IoBank0 {
    address: usize,
}

impl IoBank0 {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn gpio_status(self, n: usize) -> Reg<GpioStatus, R> { assert!(n < 30); unsafe { Reg::new(self.address + 0x0 + n * 0x8) } }
    pub const fn gpio_ctrl(self, n: usize) -> Reg<GpioCtrl, RW> { assert!(n < 30); unsafe { Reg::new(self.address + 0x4 + n * 0x8) } }
    pub const fn intr0(self) -> Reg<Intr0, RW> { unsafe { Reg::new(self.address + 0xf0) } }
    pub const fn intr1(self) -> Reg<Intr1, RW> { unsafe { Reg::new(self.address + 0xf4) } }
    pub const fn intr2(self) -> Reg<Intr2, RW> { unsafe { Reg::new(self.address + 0xf8) } }
    pub const fn intr3(self) -> Reg<Intr3, RW> { unsafe { Reg::new(self.address + 0xfc) } }
    pub const fn proc_inte0(self, n: usize) -> Reg<ProcInte0, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x100 + n * 0x30) } }
    pub const fn proc_inte1(self, n: usize) -> Reg<ProcInte1, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x104 + n * 0x30) } }
    pub const fn proc_inte2(self, n: usize) -> Reg<ProcInte2, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x108 + n * 0x30) } }
    pub const fn proc_inte3(self, n: usize) -> Reg<ProcInte3, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x10c + n * 0x30) } }
    pub const fn proc_intf0(self, n: usize) -> Reg<ProcIntf0, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x110 + n * 0x30) } }
    pub const fn proc_intf1(self, n: usize) -> Reg<ProcIntf1, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x114 + n * 0x30) } }
    pub const fn proc_intf2(self, n: usize) -> Reg<ProcIntf2, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x118 + n * 0x30) } }
    pub const fn proc_intf3(self, n: usize) -> Reg<ProcIntf3, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x11c + n * 0x30) } }
    pub const fn proc_ints0(self, n: usize) -> Reg<ProcInts0, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x120 + n * 0x30) } }
    pub const fn proc_ints1(self, n: usize) -> Reg<ProcInts1, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x124 + n * 0x30) } }
    pub const fn proc_ints2(self, n: usize) -> Reg<ProcInts2, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x128 + n * 0x30) } }
    pub const fn proc_ints3(self, n: usize) -> Reg<ProcInts3, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x12c + n * 0x30) } }
    pub const fn dormant_wake_inte0(self) -> Reg<DormantWakeInte0, RW> { unsafe { Reg::new(self.address + 0x160) } }
    pub const fn dormant_wake_inte1(self) -> Reg<DormantWakeInte1, RW> { unsafe { Reg::new(self.address + 0x164) } }
    pub const fn dormant_wake_inte2(self) -> Reg<DormantWakeInte2, RW> { unsafe { Reg::new(self.address + 0x168) } }
    pub const fn dormant_wake_inte3(self) -> Reg<DormantWakeInte3, RW> { unsafe { Reg::new(self.address + 0x16c) } }
    pub const fn dormant_wake_intf0(self) -> Reg<DormantWakeIntf0, RW> { unsafe { Reg::new(self.address + 0x170) } }
    pub const fn dormant_wake_intf1(self) -> Reg<DormantWakeIntf1, RW> { unsafe { Reg::new(self.address + 0x174) } }
    pub const fn dormant_wake_intf2(self) -> Reg<DormantWakeIntf2, RW> { unsafe { Reg::new(self.address + 0x178) } }
    pub const fn dormant_wake_intf3(self) -> Reg<DormantWakeIntf3, RW> { unsafe { Reg::new(self.address + 0x17c) } }
    pub const fn dormant_wake_ints0(self) -> Reg<DormantWakeInts0, R> { unsafe { Reg::new(self.address + 0x180) } }
    pub const fn dormant_wake_ints1(self) -> Reg<DormantWakeInts1, R> { unsafe { Reg::new(self.address + 0x184) } }
    pub const fn dormant_wake_ints2(self) -> Reg<DormantWakeInts2, R> { unsafe { Reg::new(self.address + 0x188) } }
    pub const fn dormant_wake_ints3(self) -> Reg<DormantWakeInts3, R> { unsafe { Reg::new(self.address + 0x18c) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioStatus(pub u32);

impl GpioStatus {
    pub const fn outfromperi(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn outtopad(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn oefromperi(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn oetopad(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn infrompad(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn intoperi(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn irqfrompad(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn irqtoproc(self) -> bool { get(self.0, 26, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioCtrl(pub u32);

impl GpioCtrl {
    pub const fn funcsel(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_funcsel(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn outover(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_outover(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn oeover(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_oeover(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn inover(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_inover(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn irqover(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_irqover(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr0(pub u32);

impl Intr0 {
    pub const fn gpio0_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio0_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio0_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio0_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio0_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio0_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio1_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio1_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio1_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio1_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio1_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio1_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio2_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio2_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio2_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio2_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio2_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio2_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio3_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio3_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio3_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio3_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio3_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio3_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio4_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio4_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio4_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio4_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio4_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio4_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio5_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio5_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio5_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio5_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio5_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio5_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio6_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio6_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio6_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio6_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio6_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio6_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio7_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio7_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio7_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio7_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio7_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio7_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr1(pub u32);

impl Intr1 {
    pub const fn gpio8_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio8_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio8_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio8_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio8_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio8_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio9_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio9_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio9_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio9_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio9_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio9_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio10_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio10_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio10_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio10_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio10_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio10_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio11_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio11_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio11_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio11_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio11_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio11_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio12_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio12_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio12_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio12_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio12_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio12_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio13_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio13_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio13_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio13_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio13_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio13_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio14_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio14_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio14_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio14_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio14_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio14_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio15_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio15_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio15_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio15_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio15_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio15_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr2(pub u32);

impl Intr2 {
    pub const fn gpio16_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio16_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio16_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio16_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio16_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio16_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio17_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio17_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio17_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio17_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio17_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio17_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio18_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio18_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio18_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio18_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio18_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio18_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio19_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio19_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio19_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio19_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio19_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio19_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio20_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio20_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio20_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio20_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio20_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio20_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio21_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio21_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio21_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio21_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio21_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio21_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio22_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio22_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio22_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio22_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio22_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio22_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio23_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio23_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio23_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio23_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio23_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio23_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr3(pub u32);

impl Intr3 {
    pub const fn gpio24_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio24_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio24_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio24_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio24_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio24_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio25_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio25_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio25_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio25_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio25_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio25_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio26_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio26_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio26_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio26_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio26_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio26_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio27_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio27_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio27_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio27_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio27_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio27_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio28_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio28_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio28_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio28_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio28_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio28_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio29_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio29_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio29_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio29_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio29_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio29_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcInte0(pub u32);

impl ProcInte0 {
    pub const fn gpio0_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio0_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio0_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio0_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio0_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio0_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio0_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio0_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio1_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio1_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio1_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio1_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio1_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio1_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio1_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio1_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio2_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio2_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio2_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio2_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio2_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio2_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio2_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio2_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio3_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio3_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio3_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio3_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio3_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio3_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio3_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio3_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio4_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio4_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio4_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio4_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio4_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio4_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio4_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio4_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio5_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio5_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio5_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio5_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio5_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio5_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio5_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio5_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio6_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio6_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio6_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio6_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio6_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio6_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio6_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio6_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio7_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio7_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio7_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio7_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio7_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio7_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio7_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio7_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcInte1(pub u32);

impl ProcInte1 {
    pub const fn gpio8_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio8_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio8_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio8_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio8_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio8_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio8_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio8_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio9_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio9_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio9_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio9_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio9_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio9_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio9_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio9_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio10_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio10_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio10_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio10_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio10_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio10_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio10_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio10_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio11_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio11_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio11_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio11_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio11_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio11_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio11_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio11_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio12_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio12_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio12_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio12_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio12_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio12_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio12_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio12_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio13_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio13_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio13_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio13_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio13_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio13_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio13_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio13_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio14_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio14_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio14_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio14_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio14_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio14_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio14_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio14_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio15_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio15_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio15_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio15_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio15_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio15_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio15_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio15_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcInte2(pub u32);

impl ProcInte2 {
    pub const fn gpio16_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio16_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio16_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio16_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio16_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio16_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio16_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio16_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio17_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio17_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio17_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio17_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio17_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio17_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio17_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio17_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio18_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio18_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio18_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio18_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio18_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio18_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio18_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio18_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio19_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio19_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio19_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio19_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio19_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio19_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio19_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio19_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio20_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio20_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio20_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio20_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio20_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio20_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio20_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio20_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio21_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio21_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio21_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio21_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio21_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio21_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio21_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio21_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio22_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio22_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio22_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio22_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio22_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio22_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio22_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio22_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio23_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio23_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio23_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio23_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio23_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio23_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio23_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio23_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcInte3(pub u32);

impl ProcInte3 {
    pub const fn gpio24_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio24_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio24_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio24_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio24_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio24_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio24_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio24_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio25_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio25_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio25_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio25_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio25_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio25_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio25_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio25_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio26_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio26_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio26_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio26_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio26_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio26_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio26_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio26_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio27_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio27_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio27_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio27_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio27_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio27_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio27_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio27_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio28_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio28_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio28_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio28_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio28_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio28_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio28_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio28_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio29_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio29_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio29_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio29_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio29_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio29_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio29_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio29_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcIntf0(pub u32);

impl ProcIntf0 {
    pub const fn gpio0_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio0_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio0_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio0_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio0_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio0_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio0_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio0_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio1_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio1_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio1_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio1_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio1_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio1_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio1_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio1_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio2_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio2_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio2_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio2_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio2_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio2_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio2_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio2_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio3_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio3_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio3_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio3_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio3_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio3_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio3_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio3_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio4_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio4_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio4_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio4_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio4_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio4_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio4_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio4_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio5_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio5_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio5_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio5_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio5_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio5_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio5_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio5_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio6_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio6_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio6_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio6_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio6_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio6_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio6_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio6_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio7_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio7_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio7_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio7_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio7_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio7_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio7_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio7_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcIntf1(pub u32);

impl ProcIntf1 {
    pub const fn gpio8_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio8_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio8_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio8_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio8_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio8_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio8_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio8_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio9_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio9_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio9_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio9_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio9_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio9_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio9_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio9_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio10_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio10_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio10_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio10_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio10_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio10_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio10_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio10_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio11_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio11_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio11_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio11_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio11_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio11_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio11_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio11_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio12_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio12_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio12_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio12_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio12_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio12_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio12_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio12_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio13_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio13_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio13_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio13_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio13_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio13_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio13_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio13_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio14_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio14_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio14_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio14_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio14_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio14_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio14_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio14_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio15_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio15_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio15_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio15_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio15_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio15_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio15_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio15_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcIntf2(pub u32);

impl ProcIntf2 {
    pub const fn gpio16_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio16_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio16_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio16_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio16_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio16_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio16_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio16_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio17_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio17_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio17_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio17_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio17_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio17_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio17_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio17_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio18_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio18_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio18_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio18_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio18_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio18_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio18_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio18_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio19_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio19_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio19_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio19_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio19_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio19_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio19_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio19_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio20_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio20_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio20_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio20_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio20_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio20_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio20_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio20_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio21_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio21_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio21_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio21_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio21_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio21_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio21_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio21_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio22_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio22_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio22_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio22_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio22_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio22_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio22_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio22_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio23_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio23_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio23_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio23_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio23_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio23_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio23_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio23_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcIntf3(pub u32);

impl ProcIntf3 {
    pub const fn gpio24_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio24_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio24_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio24_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio24_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio24_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio24_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio24_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio25_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio25_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio25_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio25_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio25_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio25_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio25_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio25_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio26_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio26_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio26_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio26_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio26_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio26_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio26_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio26_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio27_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio27_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio27_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio27_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio27_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio27_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio27_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio27_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio28_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio28_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio28_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio28_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio28_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio28_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio28_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio28_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio29_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio29_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio29_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio29_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio29_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio29_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio29_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio29_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcInts0(pub u32);

impl ProcInts0 {
    pub const fn gpio0_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio0_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio0_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio0_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio1_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio1_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio1_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio1_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio2_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio2_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio2_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio2_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio3_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio3_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio3_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio3_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn gpio4_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio4_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio4_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn gpio4_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn gpio5_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio5_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio5_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn gpio5_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn gpio6_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio6_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio6_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn gpio6_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn gpio7_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio7_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio7_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn gpio7_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcInts1(pub u32);

impl ProcInts1 {
    pub const fn gpio8_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio8_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio8_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio8_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio9_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio9_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio9_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio9_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio10_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio10_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio10_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio10_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio11_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio11_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio11_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio11_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn gpio12_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio12_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio12_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn gpio12_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn gpio13_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio13_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio13_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn gpio13_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn gpio14_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio14_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio14_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn gpio14_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn gpio15_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio15_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio15_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn gpio15_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcInts2(pub u32);

impl ProcInts2 {
    pub const fn gpio16_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio16_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio16_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio16_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio17_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio17_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio17_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio17_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio18_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio18_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio18_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio18_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio19_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio19_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio19_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio19_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn gpio20_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio20_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio20_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn gpio20_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn gpio21_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio21_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio21_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn gpio21_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn gpio22_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio22_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio22_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn gpio22_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn gpio23_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio23_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio23_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn gpio23_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcInts3(pub u32);

impl ProcInts3 {
    pub const fn gpio24_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio24_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio24_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio24_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio25_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio25_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio25_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio25_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio26_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio26_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio26_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio26_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio27_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio27_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio27_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio27_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn gpio28_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio28_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio28_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn gpio28_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn gpio29_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio29_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio29_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn gpio29_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeInte0(pub u32);

impl DormantWakeInte0 {
    pub const fn gpio0_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio0_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio0_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio0_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio0_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio0_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio0_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio0_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio1_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio1_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio1_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio1_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio1_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio1_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio1_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio1_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio2_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio2_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio2_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio2_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio2_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio2_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio2_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio2_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio3_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio3_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio3_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio3_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio3_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio3_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio3_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio3_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio4_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio4_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio4_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio4_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio4_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio4_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio4_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio4_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio5_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio5_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio5_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio5_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio5_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio5_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio5_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio5_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio6_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio6_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio6_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio6_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio6_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio6_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio6_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio6_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio7_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio7_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio7_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio7_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio7_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio7_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio7_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio7_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeInte1(pub u32);

impl DormantWakeInte1 {
    pub const fn gpio8_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio8_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio8_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio8_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio8_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio8_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio8_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio8_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio9_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio9_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio9_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio9_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio9_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio9_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio9_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio9_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio10_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio10_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio10_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio10_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio10_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio10_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio10_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio10_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio11_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio11_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio11_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio11_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio11_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio11_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio11_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio11_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio12_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio12_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio12_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio12_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio12_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio12_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio12_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio12_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio13_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio13_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio13_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio13_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio13_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio13_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio13_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio13_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio14_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio14_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio14_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio14_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio14_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio14_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio14_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio14_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio15_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio15_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio15_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio15_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio15_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio15_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio15_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio15_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeInte2(pub u32);

impl DormantWakeInte2 {
    pub const fn gpio16_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio16_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio16_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio16_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio16_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio16_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio16_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio16_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio17_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio17_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio17_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio17_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio17_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio17_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio17_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio17_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio18_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio18_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio18_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio18_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio18_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio18_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio18_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio18_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio19_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio19_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio19_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio19_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio19_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio19_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio19_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio19_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio20_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio20_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio20_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio20_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio20_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio20_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio20_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio20_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio21_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio21_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio21_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio21_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio21_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio21_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio21_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio21_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio22_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio22_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio22_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio22_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio22_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio22_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio22_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio22_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio23_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio23_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio23_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio23_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio23_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio23_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio23_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio23_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeInte3(pub u32);

impl DormantWakeInte3 {
    pub const fn gpio24_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio24_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio24_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio24_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio24_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio24_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio24_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio24_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio25_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio25_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio25_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio25_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio25_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio25_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio25_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio25_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio26_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio26_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio26_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio26_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio26_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio26_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio26_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio26_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio27_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio27_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio27_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio27_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio27_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio27_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio27_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio27_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio28_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio28_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio28_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio28_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio28_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio28_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio28_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio28_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio29_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio29_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio29_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio29_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio29_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio29_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio29_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio29_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeIntf0(pub u32);

impl DormantWakeIntf0 {
    pub const fn gpio0_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio0_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio0_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio0_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio0_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio0_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio0_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio0_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio1_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio1_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio1_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio1_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio1_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio1_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio1_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio1_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio2_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio2_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio2_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio2_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio2_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio2_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio2_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio2_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio3_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio3_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio3_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio3_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio3_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio3_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio3_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio3_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio4_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio4_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio4_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio4_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio4_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio4_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio4_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio4_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio5_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio5_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio5_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio5_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio5_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio5_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio5_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio5_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio6_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio6_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio6_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio6_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio6_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio6_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio6_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio6_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio7_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio7_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio7_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio7_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio7_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio7_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio7_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio7_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeIntf1(pub u32);

impl DormantWakeIntf1 {
    pub const fn gpio8_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio8_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio8_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio8_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio8_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio8_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio8_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio8_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio9_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio9_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio9_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio9_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio9_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio9_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio9_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio9_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio10_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio10_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio10_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio10_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio10_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio10_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio10_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio10_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio11_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio11_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio11_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio11_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio11_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio11_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio11_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio11_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio12_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio12_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio12_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio12_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio12_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio12_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio12_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio12_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio13_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio13_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio13_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio13_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio13_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio13_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio13_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio13_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio14_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio14_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio14_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio14_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio14_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio14_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio14_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio14_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio15_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio15_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio15_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio15_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio15_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio15_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio15_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio15_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeIntf2(pub u32);

impl DormantWakeIntf2 {
    pub const fn gpio16_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio16_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio16_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio16_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio16_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio16_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio16_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio16_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio17_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio17_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio17_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio17_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio17_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio17_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio17_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio17_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio18_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio18_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio18_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio18_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio18_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio18_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio18_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio18_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio19_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio19_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio19_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio19_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio19_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio19_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio19_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio19_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio20_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio20_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio20_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio20_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio20_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio20_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio20_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio20_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio21_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio21_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio21_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio21_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio21_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio21_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio21_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio21_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio22_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio22_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio22_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio22_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio22_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio22_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio22_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio22_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio23_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio23_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio23_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio23_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio23_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio23_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio23_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio23_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeIntf3(pub u32);

impl DormantWakeIntf3 {
    pub const fn gpio24_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio24_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio24_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio24_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio24_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio24_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio24_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio24_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio25_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio25_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio25_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio25_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio25_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio25_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio25_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio25_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio26_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio26_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio26_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio26_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio26_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio26_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio26_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio26_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio27_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio27_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio27_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio27_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio27_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio27_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio27_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio27_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio28_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio28_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio28_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio28_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio28_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio28_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio28_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio28_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio29_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio29_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio29_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio29_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio29_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio29_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio29_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio29_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeInts0(pub u32);

impl DormantWakeInts0 {
    pub const fn gpio0_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio0_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio0_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio0_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio1_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio1_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio1_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio1_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio2_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio2_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio2_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio2_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio3_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio3_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio3_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio3_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn gpio4_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio4_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio4_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn gpio4_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn gpio5_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio5_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio5_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn gpio5_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn gpio6_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio6_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio6_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn gpio6_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn gpio7_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio7_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio7_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn gpio7_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeInts1(pub u32);

impl DormantWakeInts1 {
    pub const fn gpio8_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio8_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio8_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio8_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio9_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio9_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio9_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio9_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio10_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio10_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio10_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio10_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio11_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio11_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio11_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio11_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn gpio12_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio12_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio12_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn gpio12_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn gpio13_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio13_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio13_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn gpio13_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn gpio14_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio14_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio14_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn gpio14_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn gpio15_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio15_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio15_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn gpio15_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeInts2(pub u32);

impl DormantWakeInts2 {
    pub const fn gpio16_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio16_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio16_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio16_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio17_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio17_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio17_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio17_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio18_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio18_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio18_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio18_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio19_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio19_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio19_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio19_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn gpio20_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio20_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio20_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn gpio20_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn gpio21_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio21_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio21_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn gpio21_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn gpio22_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio22_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio22_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn gpio22_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn gpio23_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio23_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio23_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn gpio23_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeInts3(pub u32);

impl DormantWakeInts3 {
    pub const fn gpio24_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio24_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio24_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio24_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio25_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio25_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio25_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio25_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio26_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio26_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio26_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio26_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio27_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio27_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio27_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio27_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn gpio28_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio28_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio28_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn gpio28_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn gpio29_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio29_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio29_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn gpio29_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
}

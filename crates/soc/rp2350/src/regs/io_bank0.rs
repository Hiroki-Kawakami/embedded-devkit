/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct IoBank0 {
    address: usize,
}

impl IoBank0 {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn gpio_status(self, n: usize) -> Reg<GpioStatus, R> { assert!(n < 48); unsafe { Reg::new(self.address + 0x0 + n * 0x8) } }
    pub const fn gpio_ctrl(self, n: usize) -> Reg<GpioCtrl, RW> { assert!(n < 48); unsafe { Reg::new(self.address + 0x4 + n * 0x8) } }
    pub const fn irqsummary_proc_secure0(self, n: usize) -> Reg<IrqsummaryProcSecure0, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x200 + n * 0x10) } }
    pub const fn irqsummary_proc_secure1(self, n: usize) -> Reg<IrqsummaryProcSecure1, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x204 + n * 0x10) } }
    pub const fn irqsummary_proc_nonsecure0(self, n: usize) -> Reg<IrqsummaryProcNonsecure0, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x208 + n * 0x10) } }
    pub const fn irqsummary_proc_nonsecure1(self, n: usize) -> Reg<IrqsummaryProcNonsecure1, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x20c + n * 0x10) } }
    pub const fn irqsummary_dormant_wake_secure0(self) -> Reg<IrqsummaryDormantWakeSecure0, R> { unsafe { Reg::new(self.address + 0x220) } }
    pub const fn irqsummary_dormant_wake_secure1(self) -> Reg<IrqsummaryDormantWakeSecure1, R> { unsafe { Reg::new(self.address + 0x224) } }
    pub const fn irqsummary_dormant_wake_nonsecure0(self) -> Reg<IrqsummaryDormantWakeNonsecure0, R> { unsafe { Reg::new(self.address + 0x228) } }
    pub const fn irqsummary_dormant_wake_nonsecure1(self) -> Reg<IrqsummaryDormantWakeNonsecure1, R> { unsafe { Reg::new(self.address + 0x22c) } }
    pub const fn intr0(self) -> Reg<Intr0, RW> { unsafe { Reg::new(self.address + 0x230) } }
    pub const fn intr1(self) -> Reg<Intr1, RW> { unsafe { Reg::new(self.address + 0x234) } }
    pub const fn intr2(self) -> Reg<Intr2, RW> { unsafe { Reg::new(self.address + 0x238) } }
    pub const fn intr3(self) -> Reg<Intr3, RW> { unsafe { Reg::new(self.address + 0x23c) } }
    pub const fn intr4(self) -> Reg<Intr4, RW> { unsafe { Reg::new(self.address + 0x240) } }
    pub const fn intr5(self) -> Reg<Intr5, RW> { unsafe { Reg::new(self.address + 0x244) } }
    pub const fn proc_inte0(self, n: usize) -> Reg<ProcInte0, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x248 + n * 0x48) } }
    pub const fn proc_inte1(self, n: usize) -> Reg<ProcInte1, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x24c + n * 0x48) } }
    pub const fn proc_inte2(self, n: usize) -> Reg<ProcInte2, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x250 + n * 0x48) } }
    pub const fn proc_inte3(self, n: usize) -> Reg<ProcInte3, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x254 + n * 0x48) } }
    pub const fn proc_inte4(self, n: usize) -> Reg<ProcInte4, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x258 + n * 0x48) } }
    pub const fn proc_inte5(self, n: usize) -> Reg<ProcInte5, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x25c + n * 0x48) } }
    pub const fn proc_intf0(self, n: usize) -> Reg<ProcIntf0, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x260 + n * 0x48) } }
    pub const fn proc_intf1(self, n: usize) -> Reg<ProcIntf1, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x264 + n * 0x48) } }
    pub const fn proc_intf2(self, n: usize) -> Reg<ProcIntf2, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x268 + n * 0x48) } }
    pub const fn proc_intf3(self, n: usize) -> Reg<ProcIntf3, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x26c + n * 0x48) } }
    pub const fn proc_intf4(self, n: usize) -> Reg<ProcIntf4, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x270 + n * 0x48) } }
    pub const fn proc_intf5(self, n: usize) -> Reg<ProcIntf5, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x274 + n * 0x48) } }
    pub const fn proc_ints0(self, n: usize) -> Reg<ProcInts0, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x278 + n * 0x48) } }
    pub const fn proc_ints1(self, n: usize) -> Reg<ProcInts1, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x27c + n * 0x48) } }
    pub const fn proc_ints2(self, n: usize) -> Reg<ProcInts2, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x280 + n * 0x48) } }
    pub const fn proc_ints3(self, n: usize) -> Reg<ProcInts3, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x284 + n * 0x48) } }
    pub const fn proc_ints4(self, n: usize) -> Reg<ProcInts4, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x288 + n * 0x48) } }
    pub const fn proc_ints5(self, n: usize) -> Reg<ProcInts5, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x28c + n * 0x48) } }
    pub const fn dormant_wake_inte0(self) -> Reg<DormantWakeInte0, RW> { unsafe { Reg::new(self.address + 0x2d8) } }
    pub const fn dormant_wake_inte1(self) -> Reg<DormantWakeInte1, RW> { unsafe { Reg::new(self.address + 0x2dc) } }
    pub const fn dormant_wake_inte2(self) -> Reg<DormantWakeInte2, RW> { unsafe { Reg::new(self.address + 0x2e0) } }
    pub const fn dormant_wake_inte3(self) -> Reg<DormantWakeInte3, RW> { unsafe { Reg::new(self.address + 0x2e4) } }
    pub const fn dormant_wake_inte4(self) -> Reg<DormantWakeInte4, RW> { unsafe { Reg::new(self.address + 0x2e8) } }
    pub const fn dormant_wake_inte5(self) -> Reg<DormantWakeInte5, RW> { unsafe { Reg::new(self.address + 0x2ec) } }
    pub const fn dormant_wake_intf0(self) -> Reg<DormantWakeIntf0, RW> { unsafe { Reg::new(self.address + 0x2f0) } }
    pub const fn dormant_wake_intf1(self) -> Reg<DormantWakeIntf1, RW> { unsafe { Reg::new(self.address + 0x2f4) } }
    pub const fn dormant_wake_intf2(self) -> Reg<DormantWakeIntf2, RW> { unsafe { Reg::new(self.address + 0x2f8) } }
    pub const fn dormant_wake_intf3(self) -> Reg<DormantWakeIntf3, RW> { unsafe { Reg::new(self.address + 0x2fc) } }
    pub const fn dormant_wake_intf4(self) -> Reg<DormantWakeIntf4, RW> { unsafe { Reg::new(self.address + 0x300) } }
    pub const fn dormant_wake_intf5(self) -> Reg<DormantWakeIntf5, RW> { unsafe { Reg::new(self.address + 0x304) } }
    pub const fn dormant_wake_ints0(self) -> Reg<DormantWakeInts0, R> { unsafe { Reg::new(self.address + 0x308) } }
    pub const fn dormant_wake_ints1(self) -> Reg<DormantWakeInts1, R> { unsafe { Reg::new(self.address + 0x30c) } }
    pub const fn dormant_wake_ints2(self) -> Reg<DormantWakeInts2, R> { unsafe { Reg::new(self.address + 0x310) } }
    pub const fn dormant_wake_ints3(self) -> Reg<DormantWakeInts3, R> { unsafe { Reg::new(self.address + 0x314) } }
    pub const fn dormant_wake_ints4(self) -> Reg<DormantWakeInts4, R> { unsafe { Reg::new(self.address + 0x318) } }
    pub const fn dormant_wake_ints5(self) -> Reg<DormantWakeInts5, R> { unsafe { Reg::new(self.address + 0x31c) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioStatus(pub u32);

impl GpioStatus {
    pub const fn outtopad(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn oetopad(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn infrompad(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn irqtoproc(self) -> bool { get(self.0, 26, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioCtrl(pub u32);

impl GpioCtrl {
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
pub struct IrqsummaryProcSecure0(pub u32);

impl IrqsummaryProcSecure0 {
    pub const fn gpio0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio12(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio13(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio14(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio15(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn gpio16(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio17(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio18(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn gpio19(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn gpio20(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio21(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio22(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn gpio23(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn gpio24(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio25(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio26(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn gpio27(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn gpio28(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio29(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio30(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn gpio31(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqsummaryProcSecure1(pub u32);

impl IrqsummaryProcSecure1 {
    pub const fn gpio32(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio33(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio34(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio35(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio36(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio37(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio38(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio39(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio40(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio41(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio42(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio43(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio44(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio45(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio46(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio47(self) -> bool { get(self.0, 15, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqsummaryProcNonsecure0(pub u32);

impl IrqsummaryProcNonsecure0 {
    pub const fn gpio0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio12(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio13(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio14(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio15(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn gpio16(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio17(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio18(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn gpio19(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn gpio20(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio21(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio22(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn gpio23(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn gpio24(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio25(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio26(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn gpio27(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn gpio28(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio29(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio30(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn gpio31(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqsummaryProcNonsecure1(pub u32);

impl IrqsummaryProcNonsecure1 {
    pub const fn gpio32(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio33(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio34(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio35(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio36(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio37(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio38(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio39(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio40(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio41(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio42(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio43(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio44(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio45(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio46(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio47(self) -> bool { get(self.0, 15, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqsummaryDormantWakeSecure0(pub u32);

impl IrqsummaryDormantWakeSecure0 {
    pub const fn gpio0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio12(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio13(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio14(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio15(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn gpio16(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio17(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio18(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn gpio19(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn gpio20(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio21(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio22(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn gpio23(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn gpio24(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio25(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio26(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn gpio27(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn gpio28(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio29(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio30(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn gpio31(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqsummaryDormantWakeSecure1(pub u32);

impl IrqsummaryDormantWakeSecure1 {
    pub const fn gpio32(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio33(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio34(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio35(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio36(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio37(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio38(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio39(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio40(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio41(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio42(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio43(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio44(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio45(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio46(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio47(self) -> bool { get(self.0, 15, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqsummaryDormantWakeNonsecure0(pub u32);

impl IrqsummaryDormantWakeNonsecure0 {
    pub const fn gpio0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio12(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio13(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio14(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio15(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn gpio16(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio17(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio18(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn gpio19(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn gpio20(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio21(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio22(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn gpio23(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn gpio24(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio25(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio26(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn gpio27(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn gpio28(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio29(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio30(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn gpio31(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqsummaryDormantWakeNonsecure1(pub u32);

impl IrqsummaryDormantWakeNonsecure1 {
    pub const fn gpio32(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio33(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio34(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio35(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio36(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio37(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio38(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio39(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio40(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio41(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio42(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio43(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio44(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio45(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio46(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio47(self) -> bool { get(self.0, 15, 1) != 0 }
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
    pub const fn gpio30_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio30_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio30_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio30_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio30_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio30_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio31_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio31_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio31_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio31_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio31_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio31_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr4(pub u32);

impl Intr4 {
    pub const fn gpio32_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio32_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio32_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio32_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio32_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio32_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio33_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio33_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio33_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio33_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio33_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio33_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio34_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio34_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio34_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio34_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio34_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio34_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio35_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio35_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio35_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio35_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio35_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio35_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio36_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio36_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio36_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio36_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio36_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio36_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio37_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio37_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio37_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio37_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio37_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio37_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio38_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio38_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio38_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio38_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio38_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio38_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio39_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio39_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio39_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio39_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio39_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio39_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr5(pub u32);

impl Intr5 {
    pub const fn gpio40_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio40_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio40_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio40_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio40_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio40_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio41_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio41_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio41_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio41_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio41_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio41_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio42_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio42_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio42_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio42_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio42_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio42_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio43_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio43_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio43_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio43_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio43_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio43_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio44_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio44_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio44_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio44_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio44_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio44_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio45_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio45_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio45_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio45_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio45_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio45_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio46_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio46_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio46_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio46_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio46_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio46_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio47_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio47_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio47_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio47_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio47_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio47_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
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
    pub const fn gpio30_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio30_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio30_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio30_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio30_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio30_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio30_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio30_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio31_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio31_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio31_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio31_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio31_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio31_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio31_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio31_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcInte4(pub u32);

impl ProcInte4 {
    pub const fn gpio32_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio32_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio32_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio32_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio32_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio32_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio32_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio32_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio33_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio33_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio33_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio33_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio33_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio33_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio33_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio33_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio34_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio34_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio34_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio34_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio34_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio34_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio34_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio34_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio35_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio35_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio35_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio35_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio35_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio35_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio35_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio35_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio36_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio36_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio36_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio36_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio36_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio36_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio36_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio36_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio37_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio37_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio37_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio37_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio37_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio37_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio37_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio37_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio38_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio38_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio38_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio38_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio38_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio38_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio38_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio38_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio39_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio39_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio39_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio39_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio39_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio39_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio39_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio39_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcInte5(pub u32);

impl ProcInte5 {
    pub const fn gpio40_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio40_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio40_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio40_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio40_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio40_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio40_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio40_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio41_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio41_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio41_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio41_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio41_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio41_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio41_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio41_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio42_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio42_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio42_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio42_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio42_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio42_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio42_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio42_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio43_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio43_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio43_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio43_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio43_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio43_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio43_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio43_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio44_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio44_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio44_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio44_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio44_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio44_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio44_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio44_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio45_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio45_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio45_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio45_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio45_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio45_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio45_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio45_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio46_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio46_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio46_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio46_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio46_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio46_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio46_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio46_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio47_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio47_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio47_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio47_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio47_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio47_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio47_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio47_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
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
    pub const fn gpio30_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio30_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio30_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio30_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio30_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio30_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio30_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio30_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio31_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio31_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio31_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio31_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio31_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio31_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio31_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio31_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcIntf4(pub u32);

impl ProcIntf4 {
    pub const fn gpio32_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio32_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio32_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio32_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio32_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio32_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio32_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio32_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio33_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio33_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio33_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio33_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio33_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio33_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio33_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio33_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio34_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio34_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio34_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio34_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio34_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio34_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio34_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio34_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio35_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio35_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio35_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio35_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio35_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio35_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio35_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio35_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio36_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio36_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio36_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio36_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio36_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio36_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio36_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio36_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio37_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio37_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio37_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio37_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio37_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio37_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio37_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio37_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio38_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio38_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio38_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio38_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio38_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio38_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio38_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio38_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio39_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio39_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio39_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio39_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio39_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio39_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio39_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio39_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcIntf5(pub u32);

impl ProcIntf5 {
    pub const fn gpio40_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio40_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio40_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio40_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio40_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio40_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio40_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio40_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio41_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio41_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio41_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio41_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio41_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio41_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio41_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio41_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio42_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio42_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio42_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio42_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio42_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio42_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio42_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio42_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio43_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio43_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio43_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio43_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio43_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio43_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio43_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio43_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio44_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio44_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio44_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio44_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio44_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio44_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio44_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio44_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio45_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio45_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio45_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio45_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio45_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio45_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio45_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio45_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio46_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio46_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio46_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio46_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio46_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio46_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio46_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio46_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio47_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio47_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio47_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio47_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio47_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio47_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio47_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio47_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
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
    pub const fn gpio30_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio30_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio30_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn gpio30_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn gpio31_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio31_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio31_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn gpio31_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcInts4(pub u32);

impl ProcInts4 {
    pub const fn gpio32_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio32_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio32_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio32_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio33_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio33_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio33_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio33_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio34_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio34_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio34_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio34_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio35_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio35_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio35_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio35_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn gpio36_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio36_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio36_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn gpio36_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn gpio37_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio37_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio37_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn gpio37_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn gpio38_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio38_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio38_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn gpio38_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn gpio39_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio39_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio39_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn gpio39_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ProcInts5(pub u32);

impl ProcInts5 {
    pub const fn gpio40_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio40_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio40_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio40_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio41_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio41_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio41_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio41_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio42_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio42_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio42_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio42_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio43_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio43_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio43_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio43_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn gpio44_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio44_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio44_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn gpio44_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn gpio45_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio45_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio45_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn gpio45_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn gpio46_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio46_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio46_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn gpio46_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn gpio47_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio47_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio47_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn gpio47_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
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
    pub const fn gpio30_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio30_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio30_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio30_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio30_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio30_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio30_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio30_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio31_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio31_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio31_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio31_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio31_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio31_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio31_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio31_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeInte4(pub u32);

impl DormantWakeInte4 {
    pub const fn gpio32_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio32_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio32_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio32_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio32_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio32_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio32_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio32_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio33_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio33_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio33_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio33_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio33_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio33_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio33_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio33_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio34_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio34_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio34_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio34_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio34_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio34_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio34_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio34_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio35_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio35_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio35_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio35_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio35_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio35_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio35_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio35_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio36_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio36_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio36_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio36_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio36_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio36_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio36_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio36_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio37_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio37_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio37_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio37_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio37_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio37_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio37_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio37_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio38_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio38_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio38_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio38_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio38_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio38_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio38_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio38_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio39_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio39_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio39_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio39_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio39_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio39_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio39_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio39_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeInte5(pub u32);

impl DormantWakeInte5 {
    pub const fn gpio40_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio40_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio40_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio40_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio40_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio40_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio40_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio40_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio41_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio41_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio41_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio41_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio41_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio41_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio41_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio41_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio42_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio42_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio42_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio42_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio42_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio42_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio42_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio42_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio43_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio43_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio43_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio43_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio43_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio43_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio43_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio43_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio44_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio44_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio44_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio44_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio44_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio44_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio44_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio44_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio45_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio45_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio45_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio45_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio45_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio45_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio45_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio45_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio46_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio46_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio46_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio46_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio46_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio46_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio46_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio46_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio47_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio47_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio47_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio47_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio47_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio47_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio47_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio47_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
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
    pub const fn gpio30_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio30_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio30_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio30_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio30_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio30_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio30_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio30_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio31_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio31_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio31_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio31_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio31_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio31_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio31_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio31_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeIntf4(pub u32);

impl DormantWakeIntf4 {
    pub const fn gpio32_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio32_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio32_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio32_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio32_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio32_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio32_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio32_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio33_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio33_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio33_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio33_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio33_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio33_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio33_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio33_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio34_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio34_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio34_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio34_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio34_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio34_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio34_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio34_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio35_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio35_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio35_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio35_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio35_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio35_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio35_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio35_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio36_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio36_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio36_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio36_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio36_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio36_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio36_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio36_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio37_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio37_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio37_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio37_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio37_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio37_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio37_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio37_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio38_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio38_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio38_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio38_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio38_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio38_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio38_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio38_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio39_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio39_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio39_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio39_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio39_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio39_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio39_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio39_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeIntf5(pub u32);

impl DormantWakeIntf5 {
    pub const fn gpio40_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio40_level_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio40_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio40_level_high(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio40_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio40_edge_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio40_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio40_edge_high(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio41_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio41_level_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio41_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio41_level_high(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio41_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio41_edge_low(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio41_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio41_edge_high(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio42_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio42_level_low(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio42_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio42_level_high(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio42_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio42_edge_low(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio42_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio42_edge_high(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio43_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio43_level_low(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio43_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio43_level_high(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio43_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio43_edge_low(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio43_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio43_edge_high(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio44_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio44_level_low(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio44_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio44_level_high(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio44_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio44_edge_low(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio44_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio44_edge_high(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio45_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio45_level_low(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio45_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio45_level_high(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio45_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio45_edge_low(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio45_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio45_edge_high(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio46_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio46_level_low(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio46_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio46_level_high(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio46_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio46_edge_low(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio46_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio46_edge_high(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn gpio47_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_gpio47_level_low(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn gpio47_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_gpio47_level_high(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn gpio47_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_gpio47_edge_low(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn gpio47_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_gpio47_edge_high(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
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
    pub const fn gpio30_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio30_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio30_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn gpio30_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn gpio31_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio31_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio31_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn gpio31_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeInts4(pub u32);

impl DormantWakeInts4 {
    pub const fn gpio32_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio32_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio32_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio32_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio33_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio33_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio33_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio33_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio34_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio34_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio34_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio34_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio35_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio35_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio35_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio35_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn gpio36_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio36_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio36_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn gpio36_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn gpio37_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio37_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio37_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn gpio37_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn gpio38_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio38_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio38_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn gpio38_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn gpio39_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio39_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio39_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn gpio39_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DormantWakeInts5(pub u32);

impl DormantWakeInts5 {
    pub const fn gpio40_level_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gpio40_level_high(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gpio40_edge_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gpio40_edge_high(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gpio41_level_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gpio41_level_high(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gpio41_edge_low(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gpio41_edge_high(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gpio42_level_low(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gpio42_level_high(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gpio42_edge_low(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gpio42_edge_high(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gpio43_level_low(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn gpio43_level_high(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn gpio43_edge_low(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn gpio43_edge_high(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn gpio44_level_low(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gpio44_level_high(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gpio44_edge_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn gpio44_edge_high(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn gpio45_level_low(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn gpio45_level_high(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gpio45_edge_low(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn gpio45_edge_high(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn gpio46_level_low(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio46_level_high(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn gpio46_edge_low(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn gpio46_edge_high(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn gpio47_level_low(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn gpio47_level_high(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn gpio47_edge_low(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn gpio47_edge_high(self) -> bool { get(self.0, 31, 1) != 0 }
}

/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/otp_debug_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct OtpDebug {
    address: usize,
}

impl OtpDebug {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn wr_dis(self) -> Reg<WrDis, R> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn blk0_backup1_w(self, n: usize) -> Reg<Blk0Backup1W, R> { assert!(1 <= n && n < 6); unsafe { Reg::new(self.address + 0x4 + (n - 1) * 0x4) } }
    pub const fn blk0_backup2_w(self, n: usize) -> Reg<Blk0Backup2W, R> { assert!(1 <= n && n < 6); unsafe { Reg::new(self.address + 0x18 + (n - 1) * 0x4) } }
    pub const fn blk0_backup3_w(self, n: usize) -> Reg<Blk0Backup3W, R> { assert!(1 <= n && n < 6); unsafe { Reg::new(self.address + 0x2c + (n - 1) * 0x4) } }
    pub const fn blk0_backup4_w(self, n: usize) -> Reg<Blk0Backup4W, R> { assert!(1 <= n && n < 6); unsafe { Reg::new(self.address + 0x40 + (n - 1) * 0x4) } }
    pub const fn blk1_w(self, n: usize) -> Reg<Blk1W, R> { assert!(1 <= n && n < 10); unsafe { Reg::new(self.address + 0x54 + (n - 1) * 0x4) } }
    pub const fn blk2_w(self, n: usize) -> Reg<Blk2W, R> { assert!(1 <= n && n < 12); unsafe { Reg::new(self.address + 0x78 + (n - 1) * 0x4) } }
    pub const fn blk3_w(self, n: usize) -> Reg<Blk3W, R> { assert!(1 <= n && n < 12); unsafe { Reg::new(self.address + 0xa4 + (n - 1) * 0x4) } }
    pub const fn blk4_w(self, n: usize) -> Reg<Blk4W, R> { assert!(1 <= n && n < 12); unsafe { Reg::new(self.address + 0xd0 + (n - 1) * 0x4) } }
    pub const fn blk5_w(self, n: usize) -> Reg<Blk5W, R> { assert!(1 <= n && n < 12); unsafe { Reg::new(self.address + 0xfc + (n - 1) * 0x4) } }
    pub const fn blk6_w(self, n: usize) -> Reg<Blk6W, R> { assert!(1 <= n && n < 12); unsafe { Reg::new(self.address + 0x128 + (n - 1) * 0x4) } }
    pub const fn blk7_w(self, n: usize) -> Reg<Blk7W, R> { assert!(1 <= n && n < 12); unsafe { Reg::new(self.address + 0x154 + (n - 1) * 0x4) } }
    pub const fn blk8_w(self, n: usize) -> Reg<Blk8W, R> { assert!(1 <= n && n < 12); unsafe { Reg::new(self.address + 0x180 + (n - 1) * 0x4) } }
    pub const fn blk9_w(self, n: usize) -> Reg<Blk9W, R> { assert!(1 <= n && n < 12); unsafe { Reg::new(self.address + 0x1ac + (n - 1) * 0x4) } }
    pub const fn blk10_w1(self) -> Reg<Blk10W1, R> { unsafe { Reg::new(self.address + 0x1d8) } }
    pub const fn blk10_w2(self) -> Reg<Blk10W2, R> { unsafe { Reg::new(self.address + 0x1dc) } }
    pub const fn blk10_w3(self) -> Reg<Blk10W3, R> { unsafe { Reg::new(self.address + 0x1e0) } }
    pub const fn blk10_w4(self) -> Reg<Blk10W4, R> { unsafe { Reg::new(self.address + 0x1e4) } }
    pub const fn blk10_w5(self) -> Reg<Blk10W5, R> { unsafe { Reg::new(self.address + 0x1e8) } }
    pub const fn blk10_w6(self) -> Reg<Blk10W6, R> { unsafe { Reg::new(self.address + 0x1ec) } }
    pub const fn blk10_w7(self) -> Reg<Blk10W7, R> { unsafe { Reg::new(self.address + 0x1f0) } }
    pub const fn blk10_w8(self) -> Reg<Blk10W8, R> { unsafe { Reg::new(self.address + 0x1f4) } }
    pub const fn blk10_w9(self) -> Reg<Blk10W9, R> { unsafe { Reg::new(self.address + 0x1f8) } }
    pub const fn blk10_w10(self) -> Reg<Blk10W10, R> { unsafe { Reg::new(self.address + 0x1fc) } }
    pub const fn blk10_w11(self) -> Reg<Blk10W11, R> { unsafe { Reg::new(self.address + 0x200) } }
    pub const fn clk(self) -> Reg<Clk, RW> { unsafe { Reg::new(self.address + 0x204) } }
    pub const fn apb2otp_en(self) -> Reg<Apb2otpEn, RW> { unsafe { Reg::new(self.address + 0x208) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x20c) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WrDis(pub u32);

impl WrDis {
    pub const fn block0_wr_dis(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk0Backup1W(pub u32);

impl Blk0Backup1W {
    pub const fn block0_backup1_w(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk0Backup2W(pub u32);

impl Blk0Backup2W {
    pub const fn block0_backup2_w(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk0Backup3W(pub u32);

impl Blk0Backup3W {
    pub const fn block0_backup3_w(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk0Backup4W(pub u32);

impl Blk0Backup4W {
    pub const fn block0_backup4_w(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk1W(pub u32);

impl Blk1W {
    pub const fn block1_w(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk2W(pub u32);

impl Blk2W {
    pub const fn block2_w(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk3W(pub u32);

impl Blk3W {
    pub const fn block3_w(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk4W(pub u32);

impl Blk4W {
    pub const fn block4_w(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk5W(pub u32);

impl Blk5W {
    pub const fn block5_w(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk6W(pub u32);

impl Blk6W {
    pub const fn block6_w(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk7W(pub u32);

impl Blk7W {
    pub const fn block7_w(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk8W(pub u32);

impl Blk8W {
    pub const fn block8_w(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk9W(pub u32);

impl Blk9W {
    pub const fn block9_w(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk10W1(pub u32);

impl Blk10W1 {
    pub const fn block10_w1(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk10W2(pub u32);

impl Blk10W2 {
    pub const fn block10_w2(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk10W3(pub u32);

impl Blk10W3 {
    pub const fn block10_w3(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk10W4(pub u32);

impl Blk10W4 {
    pub const fn block10_w4(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk10W5(pub u32);

impl Blk10W5 {
    pub const fn block10_w5(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk10W6(pub u32);

impl Blk10W6 {
    pub const fn block10_w6(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk10W7(pub u32);

impl Blk10W7 {
    pub const fn block10_w7(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk10W8(pub u32);

impl Blk10W8 {
    pub const fn block10_w8(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk10W9(pub u32);

impl Blk10W9 {
    pub const fn block10_w9(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk10W10(pub u32);

impl Blk10W10 {
    pub const fn block19_w10(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blk10W11(pub u32);

impl Blk10W11 {
    pub const fn block10_w11(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Clk(pub u32);

impl Clk {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Apb2otpEn(pub u32);

impl Apb2otpEn {
    pub const fn apb2otp_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_apb2otp_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

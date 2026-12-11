/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, Reg, get};

#[derive(Clone, Copy)]
pub struct OtpData {
    address: usize,
}

impl OtpData {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn chipid(self, n: usize) -> Reg<Chipid, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x0 + n * 0x2) } }
    pub const fn randid(self, n: usize) -> Reg<Randid, R> { assert!(n < 8); unsafe { Reg::new(self.address + 0x8 + n * 0x2) } }
    pub const fn rosc_calib(self) -> Reg<RoscCalib, R> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn lposc_calib(self) -> Reg<LposcCalib, R> { unsafe { Reg::new(self.address + 0x22) } }
    pub const fn num_gpios(self) -> Reg<NumGpios, R> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn info_crc(self, n: usize) -> Reg<InfoCrc, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x6c + n * 0x2) } }
    pub const fn flash_devinfo(self) -> Reg<FlashDevinfo, R> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn flash_partition_slot_size(self) -> Reg<FlashPartitionSlotSize, R> { unsafe { Reg::new(self.address + 0xaa) } }
    pub const fn bootsel_led_cfg(self) -> Reg<BootselLedCfg, R> { unsafe { Reg::new(self.address + 0xac) } }
    pub const fn bootsel_pll_cfg(self) -> Reg<BootselPllCfg, R> { unsafe { Reg::new(self.address + 0xae) } }
    pub const fn bootsel_xosc_cfg(self) -> Reg<BootselXoscCfg, R> { unsafe { Reg::new(self.address + 0xb0) } }
    pub const fn usb_white_label_addr(self) -> Reg<UsbWhiteLabelAddr, R> { unsafe { Reg::new(self.address + 0xb8) } }
    pub const fn otpboot_src(self) -> Reg<OtpbootSrc, R> { unsafe { Reg::new(self.address + 0xbc) } }
    pub const fn otpboot_len(self) -> Reg<OtpbootLen, R> { unsafe { Reg::new(self.address + 0xbe) } }
    pub const fn otpboot_dst(self, n: usize) -> Reg<OtpbootDst, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0xc0 + n * 0x2) } }
    pub const fn mac(self, n: usize) -> Reg<Mac, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0xc4 + n * 0x2) } }
    pub const fn bootkey_0(self, n: usize) -> Reg<Bootkey0, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x100 + n * 0x20) } }
    pub const fn bootkey_1(self, n: usize) -> Reg<Bootkey1, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x102 + n * 0x20) } }
    pub const fn bootkey_2(self, n: usize) -> Reg<Bootkey2, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x104 + n * 0x20) } }
    pub const fn bootkey_3(self, n: usize) -> Reg<Bootkey3, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x106 + n * 0x20) } }
    pub const fn bootkey_4(self, n: usize) -> Reg<Bootkey4, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x108 + n * 0x20) } }
    pub const fn bootkey_5(self, n: usize) -> Reg<Bootkey5, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x10a + n * 0x20) } }
    pub const fn bootkey_6(self, n: usize) -> Reg<Bootkey6, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x10c + n * 0x20) } }
    pub const fn bootkey_7(self, n: usize) -> Reg<Bootkey7, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x10e + n * 0x20) } }
    pub const fn bootkey_8(self, n: usize) -> Reg<Bootkey8, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x110 + n * 0x20) } }
    pub const fn bootkey_9(self, n: usize) -> Reg<Bootkey9, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x112 + n * 0x20) } }
    pub const fn bootkey_10(self, n: usize) -> Reg<Bootkey10, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x114 + n * 0x20) } }
    pub const fn bootkey_11(self, n: usize) -> Reg<Bootkey11, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x116 + n * 0x20) } }
    pub const fn bootkey_12(self, n: usize) -> Reg<Bootkey12, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x118 + n * 0x20) } }
    pub const fn bootkey_13(self, n: usize) -> Reg<Bootkey13, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x11a + n * 0x20) } }
    pub const fn bootkey_14(self, n: usize) -> Reg<Bootkey14, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x11c + n * 0x20) } }
    pub const fn bootkey_15(self, n: usize) -> Reg<Bootkey15, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x11e + n * 0x20) } }
    pub const fn key_0(self, n: usize) -> Reg<Key0, R> { assert!(n >= 1 && n < 7); unsafe { Reg::new(self.address + 0x1e80 + n * 0x10) } }
    pub const fn key_1(self, n: usize) -> Reg<Key1, R> { assert!(n >= 1 && n < 7); unsafe { Reg::new(self.address + 0x1e82 + n * 0x10) } }
    pub const fn key_2(self, n: usize) -> Reg<Key2, R> { assert!(n >= 1 && n < 7); unsafe { Reg::new(self.address + 0x1e84 + n * 0x10) } }
    pub const fn key_3(self, n: usize) -> Reg<Key3, R> { assert!(n >= 1 && n < 7); unsafe { Reg::new(self.address + 0x1e86 + n * 0x10) } }
    pub const fn key_4(self, n: usize) -> Reg<Key4, R> { assert!(n >= 1 && n < 7); unsafe { Reg::new(self.address + 0x1e88 + n * 0x10) } }
    pub const fn key_5(self, n: usize) -> Reg<Key5, R> { assert!(n >= 1 && n < 7); unsafe { Reg::new(self.address + 0x1e8a + n * 0x10) } }
    pub const fn key_6(self, n: usize) -> Reg<Key6, R> { assert!(n >= 1 && n < 7); unsafe { Reg::new(self.address + 0x1e8c + n * 0x10) } }
    pub const fn key_7(self, n: usize) -> Reg<Key7, R> { assert!(n >= 1 && n < 7); unsafe { Reg::new(self.address + 0x1e8e + n * 0x10) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Chipid(pub u32);

impl Chipid {
    pub const fn chipid(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Randid(pub u32);

impl Randid {
    pub const fn randid(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RoscCalib(pub u32);

impl RoscCalib {
    pub const fn rosc_calib(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LposcCalib(pub u32);

impl LposcCalib {
    pub const fn lposc_calib(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct NumGpios(pub u32);

impl NumGpios {
    pub const fn num_gpios(self) -> u32 { get(self.0, 0, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InfoCrc(pub u32);

impl InfoCrc {
    pub const fn info_crc(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FlashDevinfo(pub u32);

impl FlashDevinfo {
    pub const fn cs1_gpio(self) -> u32 { get(self.0, 0, 6) }
    pub const fn d8h_erase_supported(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn cs0_size(self) -> u32 { get(self.0, 8, 4) }
    pub const fn cs1_size(self) -> u32 { get(self.0, 12, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FlashPartitionSlotSize(pub u32);

impl FlashPartitionSlotSize {
    pub const fn flash_partition_slot_size(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BootselLedCfg(pub u32);

impl BootselLedCfg {
    pub const fn pin(self) -> u32 { get(self.0, 0, 6) }
    pub const fn activelow(self) -> bool { get(self.0, 8, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BootselPllCfg(pub u32);

impl BootselPllCfg {
    pub const fn fbdiv(self) -> u32 { get(self.0, 0, 9) }
    pub const fn postdiv1(self) -> u32 { get(self.0, 9, 3) }
    pub const fn postdiv2(self) -> u32 { get(self.0, 12, 3) }
    pub const fn refdiv(self) -> bool { get(self.0, 15, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BootselXoscCfg(pub u32);

impl BootselXoscCfg {
    pub const fn startup(self) -> u32 { get(self.0, 0, 14) }
    pub const fn range(self) -> u32 { get(self.0, 14, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbWhiteLabelAddr(pub u32);

impl UsbWhiteLabelAddr {
    pub const fn usb_white_label_addr(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OtpbootSrc(pub u32);

impl OtpbootSrc {
    pub const fn otpboot_src(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OtpbootLen(pub u32);

impl OtpbootLen {
    pub const fn otpboot_len(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OtpbootDst(pub u32);

impl OtpbootDst {
    pub const fn otpboot_dst(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Mac(pub u32);

impl Mac {
    pub const fn mac(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey0(pub u32);

impl Bootkey0 {
    pub const fn bootkey_0(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey1(pub u32);

impl Bootkey1 {
    pub const fn bootkey_1(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey2(pub u32);

impl Bootkey2 {
    pub const fn bootkey_2(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey3(pub u32);

impl Bootkey3 {
    pub const fn bootkey_3(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey4(pub u32);

impl Bootkey4 {
    pub const fn bootkey_4(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey5(pub u32);

impl Bootkey5 {
    pub const fn bootkey_5(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey6(pub u32);

impl Bootkey6 {
    pub const fn bootkey_6(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey7(pub u32);

impl Bootkey7 {
    pub const fn bootkey_7(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey8(pub u32);

impl Bootkey8 {
    pub const fn bootkey_8(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey9(pub u32);

impl Bootkey9 {
    pub const fn bootkey_9(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey10(pub u32);

impl Bootkey10 {
    pub const fn bootkey_10(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey11(pub u32);

impl Bootkey11 {
    pub const fn bootkey_11(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey12(pub u32);

impl Bootkey12 {
    pub const fn bootkey_12(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey13(pub u32);

impl Bootkey13 {
    pub const fn bootkey_13(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey14(pub u32);

impl Bootkey14 {
    pub const fn bootkey_14(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey15(pub u32);

impl Bootkey15 {
    pub const fn bootkey_15(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Key0(pub u32);

impl Key0 {
    pub const fn key_0(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Key1(pub u32);

impl Key1 {
    pub const fn key_1(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Key2(pub u32);

impl Key2 {
    pub const fn key_2(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Key3(pub u32);

impl Key3 {
    pub const fn key_3(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Key4(pub u32);

impl Key4 {
    pub const fn key_4(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Key5(pub u32);

impl Key5 {
    pub const fn key_5(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Key6(pub u32);

impl Key6 {
    pub const fn key_6(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Key7(pub u32);

impl Key7 {
    pub const fn key_7(self) -> u32 { get(self.0, 0, 16) }
}

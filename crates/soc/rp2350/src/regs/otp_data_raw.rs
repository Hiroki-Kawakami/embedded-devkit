/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, Reg, get};

#[derive(Clone, Copy)]
pub struct OtpDataRaw {
    address: usize,
}

impl OtpDataRaw {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn chipid(self, n: usize) -> Reg<Chipid, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x0 + n * 0x4) } }
    pub const fn randid(self, n: usize) -> Reg<Randid, R> { assert!(n < 8); unsafe { Reg::new(self.address + 0x10 + n * 0x4) } }
    pub const fn rosc_calib(self) -> Reg<RoscCalib, R> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn lposc_calib(self) -> Reg<LposcCalib, R> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn num_gpios(self) -> Reg<NumGpios, R> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn info_crc(self, n: usize) -> Reg<InfoCrc, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0xd8 + n * 0x4) } }
    pub const fn crit0(self) -> Reg<Crit0, R> { unsafe { Reg::new(self.address + 0xe0) } }
    pub const fn crit0_r(self, n: usize) -> Reg<Crit0R, R> { assert!(n >= 1 && n < 8); unsafe { Reg::new(self.address + 0xe0 + n * 0x4) } }
    pub const fn crit1(self) -> Reg<Crit1, R> { unsafe { Reg::new(self.address + 0x100) } }
    pub const fn crit1_r1(self) -> Reg<Crit1R1, R> { unsafe { Reg::new(self.address + 0x104) } }
    pub const fn crit1_r2(self) -> Reg<Crit1R2, R> { unsafe { Reg::new(self.address + 0x108) } }
    pub const fn crit1_r3(self) -> Reg<Crit1R3, R> { unsafe { Reg::new(self.address + 0x10c) } }
    pub const fn crit1_r4(self) -> Reg<Crit1R4, R> { unsafe { Reg::new(self.address + 0x110) } }
    pub const fn crit1_r5(self) -> Reg<Crit1R5, R> { unsafe { Reg::new(self.address + 0x114) } }
    pub const fn crit1_r6(self) -> Reg<Crit1R6, R> { unsafe { Reg::new(self.address + 0x118) } }
    pub const fn crit1_r7(self) -> Reg<Crit1R7, R> { unsafe { Reg::new(self.address + 0x11c) } }
    pub const fn boot_flags0(self) -> Reg<BootFlags0, R> { unsafe { Reg::new(self.address + 0x120) } }
    pub const fn boot_flags_r1(self, n: usize) -> Reg<BootFlagsR1, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x124 + n * 0xc) } }
    pub const fn boot_flags_r2(self, n: usize) -> Reg<BootFlagsR2, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x128 + n * 0xc) } }
    pub const fn boot_flags1(self) -> Reg<BootFlags1, R> { unsafe { Reg::new(self.address + 0x12c) } }
    pub const fn default_boot_version(self, n: usize) -> Reg<DefaultBootVersion, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x138 + n * 0xc) } }
    pub const fn default_boot_version_r1(self, n: usize) -> Reg<DefaultBootVersionR1, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x13c + n * 0xc) } }
    pub const fn default_boot_version_r2(self, n: usize) -> Reg<DefaultBootVersionR2, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x140 + n * 0xc) } }
    pub const fn flash_devinfo(self) -> Reg<FlashDevinfo, R> { unsafe { Reg::new(self.address + 0x150) } }
    pub const fn flash_partition_slot_size(self) -> Reg<FlashPartitionSlotSize, R> { unsafe { Reg::new(self.address + 0x154) } }
    pub const fn bootsel_led_cfg(self) -> Reg<BootselLedCfg, R> { unsafe { Reg::new(self.address + 0x158) } }
    pub const fn bootsel_pll_cfg(self) -> Reg<BootselPllCfg, R> { unsafe { Reg::new(self.address + 0x15c) } }
    pub const fn bootsel_xosc_cfg(self) -> Reg<BootselXoscCfg, R> { unsafe { Reg::new(self.address + 0x160) } }
    pub const fn usb_boot_flags(self) -> Reg<UsbBootFlags, R> { unsafe { Reg::new(self.address + 0x164) } }
    pub const fn usb_boot_flags_r(self, n: usize) -> Reg<UsbBootFlagsR, R> { assert!(n >= 1 && n < 3); unsafe { Reg::new(self.address + 0x164 + n * 0x4) } }
    pub const fn usb_white_label_addr(self) -> Reg<UsbWhiteLabelAddr, R> { unsafe { Reg::new(self.address + 0x170) } }
    pub const fn otpboot_src(self) -> Reg<OtpbootSrc, R> { unsafe { Reg::new(self.address + 0x178) } }
    pub const fn otpboot_len(self) -> Reg<OtpbootLen, R> { unsafe { Reg::new(self.address + 0x17c) } }
    pub const fn otpboot_dst(self, n: usize) -> Reg<OtpbootDst, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x180 + n * 0x4) } }
    pub const fn mac(self, n: usize) -> Reg<Mac, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x188 + n * 0x4) } }
    pub const fn bootkey_0(self, n: usize) -> Reg<Bootkey0, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x200 + n * 0x40) } }
    pub const fn bootkey_1(self, n: usize) -> Reg<Bootkey1, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x204 + n * 0x40) } }
    pub const fn bootkey_2(self, n: usize) -> Reg<Bootkey2, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x208 + n * 0x40) } }
    pub const fn bootkey_3(self, n: usize) -> Reg<Bootkey3, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x20c + n * 0x40) } }
    pub const fn bootkey_4(self, n: usize) -> Reg<Bootkey4, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x210 + n * 0x40) } }
    pub const fn bootkey_5(self, n: usize) -> Reg<Bootkey5, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x214 + n * 0x40) } }
    pub const fn bootkey_6(self, n: usize) -> Reg<Bootkey6, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x218 + n * 0x40) } }
    pub const fn bootkey_7(self, n: usize) -> Reg<Bootkey7, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x21c + n * 0x40) } }
    pub const fn bootkey_8(self, n: usize) -> Reg<Bootkey8, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x220 + n * 0x40) } }
    pub const fn bootkey_9(self, n: usize) -> Reg<Bootkey9, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x224 + n * 0x40) } }
    pub const fn bootkey_10(self, n: usize) -> Reg<Bootkey10, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x228 + n * 0x40) } }
    pub const fn bootkey_11(self, n: usize) -> Reg<Bootkey11, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x22c + n * 0x40) } }
    pub const fn bootkey_12(self, n: usize) -> Reg<Bootkey12, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x230 + n * 0x40) } }
    pub const fn bootkey_13(self, n: usize) -> Reg<Bootkey13, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x234 + n * 0x40) } }
    pub const fn bootkey_14(self, n: usize) -> Reg<Bootkey14, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x238 + n * 0x40) } }
    pub const fn bootkey_15(self, n: usize) -> Reg<Bootkey15, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x23c + n * 0x40) } }
    pub const fn key_0(self, n: usize) -> Reg<Key0, R> { assert!(n >= 1 && n < 7); unsafe { Reg::new(self.address + 0x3d00 + n * 0x20) } }
    pub const fn key_1(self, n: usize) -> Reg<Key1, R> { assert!(n >= 1 && n < 7); unsafe { Reg::new(self.address + 0x3d04 + n * 0x20) } }
    pub const fn key_2(self, n: usize) -> Reg<Key2, R> { assert!(n >= 1 && n < 7); unsafe { Reg::new(self.address + 0x3d08 + n * 0x20) } }
    pub const fn key_3(self, n: usize) -> Reg<Key3, R> { assert!(n >= 1 && n < 7); unsafe { Reg::new(self.address + 0x3d0c + n * 0x20) } }
    pub const fn key_4(self, n: usize) -> Reg<Key4, R> { assert!(n >= 1 && n < 7); unsafe { Reg::new(self.address + 0x3d10 + n * 0x20) } }
    pub const fn key_5(self, n: usize) -> Reg<Key5, R> { assert!(n >= 1 && n < 7); unsafe { Reg::new(self.address + 0x3d14 + n * 0x20) } }
    pub const fn key_6(self, n: usize) -> Reg<Key6, R> { assert!(n >= 1 && n < 7); unsafe { Reg::new(self.address + 0x3d18 + n * 0x20) } }
    pub const fn key_7(self, n: usize) -> Reg<Key7, R> { assert!(n >= 1 && n < 7); unsafe { Reg::new(self.address + 0x3d1c + n * 0x20) } }
    pub const fn key_valid(self, n: usize) -> Reg<KeyValid, R> { assert!(n >= 1 && n < 7); unsafe { Reg::new(self.address + 0x3de0 + n * 0x4) } }
    pub const fn page0_lock0(self) -> Reg<Page0Lock0, R> { unsafe { Reg::new(self.address + 0x3e00) } }
    pub const fn page_lock1(self, n: usize) -> Reg<PageLock1, R> { assert!(n < 64); unsafe { Reg::new(self.address + 0x3e04 + n * 0x8) } }
    pub const fn page1_lock0(self) -> Reg<Page1Lock0, R> { unsafe { Reg::new(self.address + 0x3e08) } }
    pub const fn page2_lock0(self) -> Reg<Page2Lock0, R> { unsafe { Reg::new(self.address + 0x3e10) } }
    pub const fn page3_lock0(self) -> Reg<Page3Lock0, R> { unsafe { Reg::new(self.address + 0x3e18) } }
    pub const fn page4_lock0(self) -> Reg<Page4Lock0, R> { unsafe { Reg::new(self.address + 0x3e20) } }
    pub const fn page5_lock0(self) -> Reg<Page5Lock0, R> { unsafe { Reg::new(self.address + 0x3e28) } }
    pub const fn page6_lock0(self) -> Reg<Page6Lock0, R> { unsafe { Reg::new(self.address + 0x3e30) } }
    pub const fn page7_lock0(self) -> Reg<Page7Lock0, R> { unsafe { Reg::new(self.address + 0x3e38) } }
    pub const fn page8_lock0(self) -> Reg<Page8Lock0, R> { unsafe { Reg::new(self.address + 0x3e40) } }
    pub const fn page9_lock0(self) -> Reg<Page9Lock0, R> { unsafe { Reg::new(self.address + 0x3e48) } }
    pub const fn page10_lock0(self) -> Reg<Page10Lock0, R> { unsafe { Reg::new(self.address + 0x3e50) } }
    pub const fn page11_lock0(self) -> Reg<Page11Lock0, R> { unsafe { Reg::new(self.address + 0x3e58) } }
    pub const fn page12_lock0(self) -> Reg<Page12Lock0, R> { unsafe { Reg::new(self.address + 0x3e60) } }
    pub const fn page13_lock0(self) -> Reg<Page13Lock0, R> { unsafe { Reg::new(self.address + 0x3e68) } }
    pub const fn page14_lock0(self) -> Reg<Page14Lock0, R> { unsafe { Reg::new(self.address + 0x3e70) } }
    pub const fn page15_lock0(self) -> Reg<Page15Lock0, R> { unsafe { Reg::new(self.address + 0x3e78) } }
    pub const fn page16_lock0(self) -> Reg<Page16Lock0, R> { unsafe { Reg::new(self.address + 0x3e80) } }
    pub const fn page17_lock0(self) -> Reg<Page17Lock0, R> { unsafe { Reg::new(self.address + 0x3e88) } }
    pub const fn page18_lock0(self) -> Reg<Page18Lock0, R> { unsafe { Reg::new(self.address + 0x3e90) } }
    pub const fn page19_lock0(self) -> Reg<Page19Lock0, R> { unsafe { Reg::new(self.address + 0x3e98) } }
    pub const fn page20_lock0(self) -> Reg<Page20Lock0, R> { unsafe { Reg::new(self.address + 0x3ea0) } }
    pub const fn page21_lock0(self) -> Reg<Page21Lock0, R> { unsafe { Reg::new(self.address + 0x3ea8) } }
    pub const fn page22_lock0(self) -> Reg<Page22Lock0, R> { unsafe { Reg::new(self.address + 0x3eb0) } }
    pub const fn page23_lock0(self) -> Reg<Page23Lock0, R> { unsafe { Reg::new(self.address + 0x3eb8) } }
    pub const fn page24_lock0(self) -> Reg<Page24Lock0, R> { unsafe { Reg::new(self.address + 0x3ec0) } }
    pub const fn page25_lock0(self) -> Reg<Page25Lock0, R> { unsafe { Reg::new(self.address + 0x3ec8) } }
    pub const fn page26_lock0(self) -> Reg<Page26Lock0, R> { unsafe { Reg::new(self.address + 0x3ed0) } }
    pub const fn page27_lock0(self) -> Reg<Page27Lock0, R> { unsafe { Reg::new(self.address + 0x3ed8) } }
    pub const fn page28_lock0(self) -> Reg<Page28Lock0, R> { unsafe { Reg::new(self.address + 0x3ee0) } }
    pub const fn page29_lock0(self) -> Reg<Page29Lock0, R> { unsafe { Reg::new(self.address + 0x3ee8) } }
    pub const fn page30_lock0(self) -> Reg<Page30Lock0, R> { unsafe { Reg::new(self.address + 0x3ef0) } }
    pub const fn page31_lock0(self) -> Reg<Page31Lock0, R> { unsafe { Reg::new(self.address + 0x3ef8) } }
    pub const fn page32_lock0(self) -> Reg<Page32Lock0, R> { unsafe { Reg::new(self.address + 0x3f00) } }
    pub const fn page33_lock0(self) -> Reg<Page33Lock0, R> { unsafe { Reg::new(self.address + 0x3f08) } }
    pub const fn page34_lock0(self) -> Reg<Page34Lock0, R> { unsafe { Reg::new(self.address + 0x3f10) } }
    pub const fn page35_lock0(self) -> Reg<Page35Lock0, R> { unsafe { Reg::new(self.address + 0x3f18) } }
    pub const fn page36_lock0(self) -> Reg<Page36Lock0, R> { unsafe { Reg::new(self.address + 0x3f20) } }
    pub const fn page37_lock0(self) -> Reg<Page37Lock0, R> { unsafe { Reg::new(self.address + 0x3f28) } }
    pub const fn page38_lock0(self) -> Reg<Page38Lock0, R> { unsafe { Reg::new(self.address + 0x3f30) } }
    pub const fn page39_lock0(self) -> Reg<Page39Lock0, R> { unsafe { Reg::new(self.address + 0x3f38) } }
    pub const fn page40_lock0(self) -> Reg<Page40Lock0, R> { unsafe { Reg::new(self.address + 0x3f40) } }
    pub const fn page41_lock0(self) -> Reg<Page41Lock0, R> { unsafe { Reg::new(self.address + 0x3f48) } }
    pub const fn page42_lock0(self) -> Reg<Page42Lock0, R> { unsafe { Reg::new(self.address + 0x3f50) } }
    pub const fn page43_lock0(self) -> Reg<Page43Lock0, R> { unsafe { Reg::new(self.address + 0x3f58) } }
    pub const fn page44_lock0(self) -> Reg<Page44Lock0, R> { unsafe { Reg::new(self.address + 0x3f60) } }
    pub const fn page45_lock0(self) -> Reg<Page45Lock0, R> { unsafe { Reg::new(self.address + 0x3f68) } }
    pub const fn page46_lock0(self) -> Reg<Page46Lock0, R> { unsafe { Reg::new(self.address + 0x3f70) } }
    pub const fn page47_lock0(self) -> Reg<Page47Lock0, R> { unsafe { Reg::new(self.address + 0x3f78) } }
    pub const fn page48_lock0(self) -> Reg<Page48Lock0, R> { unsafe { Reg::new(self.address + 0x3f80) } }
    pub const fn page49_lock0(self) -> Reg<Page49Lock0, R> { unsafe { Reg::new(self.address + 0x3f88) } }
    pub const fn page50_lock0(self) -> Reg<Page50Lock0, R> { unsafe { Reg::new(self.address + 0x3f90) } }
    pub const fn page51_lock0(self) -> Reg<Page51Lock0, R> { unsafe { Reg::new(self.address + 0x3f98) } }
    pub const fn page52_lock0(self) -> Reg<Page52Lock0, R> { unsafe { Reg::new(self.address + 0x3fa0) } }
    pub const fn page53_lock0(self) -> Reg<Page53Lock0, R> { unsafe { Reg::new(self.address + 0x3fa8) } }
    pub const fn page54_lock0(self) -> Reg<Page54Lock0, R> { unsafe { Reg::new(self.address + 0x3fb0) } }
    pub const fn page55_lock0(self) -> Reg<Page55Lock0, R> { unsafe { Reg::new(self.address + 0x3fb8) } }
    pub const fn page56_lock0(self) -> Reg<Page56Lock0, R> { unsafe { Reg::new(self.address + 0x3fc0) } }
    pub const fn page57_lock0(self) -> Reg<Page57Lock0, R> { unsafe { Reg::new(self.address + 0x3fc8) } }
    pub const fn page58_lock0(self) -> Reg<Page58Lock0, R> { unsafe { Reg::new(self.address + 0x3fd0) } }
    pub const fn page59_lock0(self) -> Reg<Page59Lock0, R> { unsafe { Reg::new(self.address + 0x3fd8) } }
    pub const fn page60_lock0(self) -> Reg<Page60Lock0, R> { unsafe { Reg::new(self.address + 0x3fe0) } }
    pub const fn page61_lock0(self) -> Reg<Page61Lock0, R> { unsafe { Reg::new(self.address + 0x3fe8) } }
    pub const fn page62_lock0(self) -> Reg<Page62Lock0, R> { unsafe { Reg::new(self.address + 0x3ff0) } }
    pub const fn page63_lock0(self) -> Reg<Page63Lock0, R> { unsafe { Reg::new(self.address + 0x3ff8) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Chipid(pub u32);

impl Chipid {
    pub const fn chipid(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Randid(pub u32);

impl Randid {
    pub const fn randid(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RoscCalib(pub u32);

impl RoscCalib {
    pub const fn rosc_calib(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LposcCalib(pub u32);

impl LposcCalib {
    pub const fn lposc_calib(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct NumGpios(pub u32);

impl NumGpios {
    pub const fn num_gpios(self) -> u32 { get(self.0, 0, 8) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InfoCrc(pub u32);

impl InfoCrc {
    pub const fn info_crc(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Crit0(pub u32);

impl Crit0 {
    pub const fn arm_disable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn riscv_disable(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Crit0R(pub u32);

impl Crit0R {
    pub const fn crit0_r(self) -> u32 { get(self.0, 0, 24) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Crit1(pub u32);

impl Crit1 {
    pub const fn secure_boot_enable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn secure_debug_disable(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn debug_disable(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn boot_arch(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn glitch_detector_enable(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn glitch_detector_sens(self) -> u32 { get(self.0, 5, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Crit1R1(pub u32);

impl Crit1R1 {
    pub const fn crit1_r1(self) -> u32 { get(self.0, 0, 24) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Crit1R2(pub u32);

impl Crit1R2 {
    pub const fn crit1_r2(self) -> u32 { get(self.0, 0, 24) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Crit1R3(pub u32);

impl Crit1R3 {
    pub const fn crit1_r3(self) -> u32 { get(self.0, 0, 24) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Crit1R4(pub u32);

impl Crit1R4 {
    pub const fn crit1_r4(self) -> u32 { get(self.0, 0, 24) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Crit1R5(pub u32);

impl Crit1R5 {
    pub const fn crit1_r5(self) -> u32 { get(self.0, 0, 24) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Crit1R6(pub u32);

impl Crit1R6 {
    pub const fn crit1_r6(self) -> u32 { get(self.0, 0, 24) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Crit1R7(pub u32);

impl Crit1R7 {
    pub const fn crit1_r7(self) -> u32 { get(self.0, 0, 24) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BootFlags0(pub u32);

impl BootFlags0 {
    pub const fn enable_bootsel_led(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn enable_bootsel_non_default_pll_xosc_cfg(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn flash_io_voltage_1v8(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn fast_sigcheck_rosc_div(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn flash_devinfo_enable(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn override_flash_partition_slot_size(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn single_flash_binary(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn disable_auto_switch_arch(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn secure_partition_table(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn hashed_partition_table(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn rollback_required(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn disable_flash_boot(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn disable_otp_boot(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn enable_otp_boot(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn disable_power_scratch(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn disable_watchdog_scratch(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn disable_bootsel_usb_msd_ifc(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn disable_bootsel_usb_picoboot_ifc(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn disable_bootsel_uart_boot(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn disable_xip_access_on_sram_entry(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn disable_sram_window_boot(self) -> bool { get(self.0, 21, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BootFlagsR1(pub u32);

impl BootFlagsR1 {
    pub const fn boot_flags_r1(self) -> u32 { get(self.0, 0, 24) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BootFlagsR2(pub u32);

impl BootFlagsR2 {
    pub const fn boot_flags_r2(self) -> u32 { get(self.0, 0, 24) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BootFlags1(pub u32);

impl BootFlags1 {
    pub const fn key_valid(self) -> u32 { get(self.0, 0, 4) }
    pub const fn key_invalid(self) -> u32 { get(self.0, 8, 4) }
    pub const fn double_tap_delay(self) -> u32 { get(self.0, 16, 3) }
    pub const fn double_tap(self) -> bool { get(self.0, 19, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DefaultBootVersion(pub u32);

impl DefaultBootVersion {
    pub const fn default_boot_version(self) -> u32 { get(self.0, 0, 24) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DefaultBootVersionR1(pub u32);

impl DefaultBootVersionR1 {
    pub const fn default_boot_version_r1(self) -> u32 { get(self.0, 0, 24) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DefaultBootVersionR2(pub u32);

impl DefaultBootVersionR2 {
    pub const fn default_boot_version_r2(self) -> u32 { get(self.0, 0, 24) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FlashDevinfo(pub u32);

impl FlashDevinfo {
    pub const fn cs1_gpio(self) -> u32 { get(self.0, 0, 6) }
    pub const fn d8h_erase_supported(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn cs0_size(self) -> u32 { get(self.0, 8, 4) }
    pub const fn cs1_size(self) -> u32 { get(self.0, 12, 4) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FlashPartitionSlotSize(pub u32);

impl FlashPartitionSlotSize {
    pub const fn flash_partition_slot_size(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BootselLedCfg(pub u32);

impl BootselLedCfg {
    pub const fn pin(self) -> u32 { get(self.0, 0, 6) }
    pub const fn activelow(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BootselPllCfg(pub u32);

impl BootselPllCfg {
    pub const fn fbdiv(self) -> u32 { get(self.0, 0, 9) }
    pub const fn postdiv1(self) -> u32 { get(self.0, 9, 3) }
    pub const fn postdiv2(self) -> u32 { get(self.0, 12, 3) }
    pub const fn refdiv(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BootselXoscCfg(pub u32);

impl BootselXoscCfg {
    pub const fn startup(self) -> u32 { get(self.0, 0, 14) }
    pub const fn range(self) -> u32 { get(self.0, 14, 2) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbBootFlags(pub u32);

impl UsbBootFlags {
    pub const fn wl_usb_device_vid_value_valid(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn wl_usb_device_pid_value_valid(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn wl_usb_device_serial_number_value_valid(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn wl_usb_device_lang_id_value_valid(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn wl_usb_device_manufacturer_strdef_valid(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn wl_usb_device_product_strdef_valid(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn wl_usb_device_serial_number_strdef_valid(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn wl_usb_config_attributes_max_power_values_valid(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn wl_volume_label_strdef_valid(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn wl_scsi_inquiry_vendor_strdef_valid(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn wl_scsi_inquiry_product_strdef_valid(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn wl_scsi_inquiry_version_strdef_valid(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn wl_index_htm_redirect_url_strdef_valid(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn wl_index_htm_redirect_name_strdef_valid(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn wl_info_uf2_txt_model_strdef_valid(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn wl_info_uf2_txt_board_id_strdef_valid(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn white_label_addr_valid(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn dp_dm_swap(self) -> bool { get(self.0, 23, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbBootFlagsR(pub u32);

impl UsbBootFlagsR {
    pub const fn usb_boot_flags_r(self) -> u32 { get(self.0, 0, 24) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbWhiteLabelAddr(pub u32);

impl UsbWhiteLabelAddr {
    pub const fn usb_white_label_addr(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OtpbootSrc(pub u32);

impl OtpbootSrc {
    pub const fn otpboot_src(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OtpbootLen(pub u32);

impl OtpbootLen {
    pub const fn otpboot_len(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OtpbootDst(pub u32);

impl OtpbootDst {
    pub const fn otpboot_dst(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Mac(pub u32);

impl Mac {
    pub const fn mac(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey0(pub u32);

impl Bootkey0 {
    pub const fn bootkey_0(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey1(pub u32);

impl Bootkey1 {
    pub const fn bootkey_1(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey2(pub u32);

impl Bootkey2 {
    pub const fn bootkey_2(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey3(pub u32);

impl Bootkey3 {
    pub const fn bootkey_3(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey4(pub u32);

impl Bootkey4 {
    pub const fn bootkey_4(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey5(pub u32);

impl Bootkey5 {
    pub const fn bootkey_5(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey6(pub u32);

impl Bootkey6 {
    pub const fn bootkey_6(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey7(pub u32);

impl Bootkey7 {
    pub const fn bootkey_7(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey8(pub u32);

impl Bootkey8 {
    pub const fn bootkey_8(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey9(pub u32);

impl Bootkey9 {
    pub const fn bootkey_9(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey10(pub u32);

impl Bootkey10 {
    pub const fn bootkey_10(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey11(pub u32);

impl Bootkey11 {
    pub const fn bootkey_11(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey12(pub u32);

impl Bootkey12 {
    pub const fn bootkey_12(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey13(pub u32);

impl Bootkey13 {
    pub const fn bootkey_13(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey14(pub u32);

impl Bootkey14 {
    pub const fn bootkey_14(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootkey15(pub u32);

impl Bootkey15 {
    pub const fn bootkey_15(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Key0(pub u32);

impl Key0 {
    pub const fn key_0(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Key1(pub u32);

impl Key1 {
    pub const fn key_1(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Key2(pub u32);

impl Key2 {
    pub const fn key_2(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Key3(pub u32);

impl Key3 {
    pub const fn key_3(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Key4(pub u32);

impl Key4 {
    pub const fn key_4(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Key5(pub u32);

impl Key5 {
    pub const fn key_5(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Key6(pub u32);

impl Key6 {
    pub const fn key_6(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Key7(pub u32);

impl Key7 {
    pub const fn key_7(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ecc(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct KeyValid(pub u32);

impl KeyValid {
    pub const fn valid(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn valid_r1(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn valid_r2(self) -> bool { get(self.0, 16, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page0Lock0(pub u32);

impl Page0Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PageLock1(pub u32);

impl PageLock1 {
    pub const fn lock_s(self) -> u32 { get(self.0, 0, 2) }
    pub const fn lock_ns(self) -> u32 { get(self.0, 2, 2) }
    pub const fn lock_bl(self) -> u32 { get(self.0, 4, 2) }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page1Lock0(pub u32);

impl Page1Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page2Lock0(pub u32);

impl Page2Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page3Lock0(pub u32);

impl Page3Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page4Lock0(pub u32);

impl Page4Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page5Lock0(pub u32);

impl Page5Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page6Lock0(pub u32);

impl Page6Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page7Lock0(pub u32);

impl Page7Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page8Lock0(pub u32);

impl Page8Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page9Lock0(pub u32);

impl Page9Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page10Lock0(pub u32);

impl Page10Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page11Lock0(pub u32);

impl Page11Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page12Lock0(pub u32);

impl Page12Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page13Lock0(pub u32);

impl Page13Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page14Lock0(pub u32);

impl Page14Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page15Lock0(pub u32);

impl Page15Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page16Lock0(pub u32);

impl Page16Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page17Lock0(pub u32);

impl Page17Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page18Lock0(pub u32);

impl Page18Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page19Lock0(pub u32);

impl Page19Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page20Lock0(pub u32);

impl Page20Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page21Lock0(pub u32);

impl Page21Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page22Lock0(pub u32);

impl Page22Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page23Lock0(pub u32);

impl Page23Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page24Lock0(pub u32);

impl Page24Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page25Lock0(pub u32);

impl Page25Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page26Lock0(pub u32);

impl Page26Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page27Lock0(pub u32);

impl Page27Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page28Lock0(pub u32);

impl Page28Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page29Lock0(pub u32);

impl Page29Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page30Lock0(pub u32);

impl Page30Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page31Lock0(pub u32);

impl Page31Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page32Lock0(pub u32);

impl Page32Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page33Lock0(pub u32);

impl Page33Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page34Lock0(pub u32);

impl Page34Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page35Lock0(pub u32);

impl Page35Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page36Lock0(pub u32);

impl Page36Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page37Lock0(pub u32);

impl Page37Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page38Lock0(pub u32);

impl Page38Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page39Lock0(pub u32);

impl Page39Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page40Lock0(pub u32);

impl Page40Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page41Lock0(pub u32);

impl Page41Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page42Lock0(pub u32);

impl Page42Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page43Lock0(pub u32);

impl Page43Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page44Lock0(pub u32);

impl Page44Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page45Lock0(pub u32);

impl Page45Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page46Lock0(pub u32);

impl Page46Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page47Lock0(pub u32);

impl Page47Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page48Lock0(pub u32);

impl Page48Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page49Lock0(pub u32);

impl Page49Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page50Lock0(pub u32);

impl Page50Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page51Lock0(pub u32);

impl Page51Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page52Lock0(pub u32);

impl Page52Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page53Lock0(pub u32);

impl Page53Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page54Lock0(pub u32);

impl Page54Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page55Lock0(pub u32);

impl Page55Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page56Lock0(pub u32);

impl Page56Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page57Lock0(pub u32);

impl Page57Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page58Lock0(pub u32);

impl Page58Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page59Lock0(pub u32);

impl Page59Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page60Lock0(pub u32);

impl Page60Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page61Lock0(pub u32);

impl Page61Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page62Lock0(pub u32);

impl Page62Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Page63Lock0(pub u32);

impl Page63Lock0 {
    pub const fn key_w(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key_r(self) -> u32 { get(self.0, 3, 3) }
    pub const fn no_key_state(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn rma(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn r1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn r2(self) -> u32 { get(self.0, 16, 8) }
}

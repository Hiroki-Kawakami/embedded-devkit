/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2040.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Ppb {
    address: usize,
}

impl Ppb {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn syst_csr(self) -> Reg<SystCsr, RW> { unsafe { Reg::new(self.address + 0xe010) } }
    pub const fn syst_rvr(self) -> Reg<SystRvr, RW> { unsafe { Reg::new(self.address + 0xe014) } }
    pub const fn syst_cvr(self) -> Reg<SystCvr, RW> { unsafe { Reg::new(self.address + 0xe018) } }
    pub const fn syst_calib(self) -> Reg<SystCalib, R> { unsafe { Reg::new(self.address + 0xe01c) } }
    pub const fn nvic_iser(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0xe100) } }
    pub const fn nvic_icer(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0xe180) } }
    pub const fn nvic_ispr(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0xe200) } }
    pub const fn nvic_icpr(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0xe280) } }
    pub const fn nvic_ipr0(self) -> Reg<NvicIpr0, RW> { unsafe { Reg::new(self.address + 0xe400) } }
    pub const fn nvic_ipr1(self) -> Reg<NvicIpr1, RW> { unsafe { Reg::new(self.address + 0xe404) } }
    pub const fn nvic_ipr2(self) -> Reg<NvicIpr2, RW> { unsafe { Reg::new(self.address + 0xe408) } }
    pub const fn nvic_ipr3(self) -> Reg<NvicIpr3, RW> { unsafe { Reg::new(self.address + 0xe40c) } }
    pub const fn nvic_ipr4(self) -> Reg<NvicIpr4, RW> { unsafe { Reg::new(self.address + 0xe410) } }
    pub const fn nvic_ipr5(self) -> Reg<NvicIpr5, RW> { unsafe { Reg::new(self.address + 0xe414) } }
    pub const fn nvic_ipr6(self) -> Reg<NvicIpr6, RW> { unsafe { Reg::new(self.address + 0xe418) } }
    pub const fn nvic_ipr7(self) -> Reg<NvicIpr7, RW> { unsafe { Reg::new(self.address + 0xe41c) } }
    pub const fn cpuid(self) -> Reg<Cpuid, R> { unsafe { Reg::new(self.address + 0xed00) } }
    pub const fn icsr(self) -> Reg<Icsr, RW> { unsafe { Reg::new(self.address + 0xed04) } }
    pub const fn vtor(self) -> Reg<Vtor, RW> { unsafe { Reg::new(self.address + 0xed08) } }
    pub const fn aircr(self) -> Reg<Aircr, RW> { unsafe { Reg::new(self.address + 0xed0c) } }
    pub const fn scr(self) -> Reg<Scr, RW> { unsafe { Reg::new(self.address + 0xed10) } }
    pub const fn ccr(self) -> Reg<Ccr, R> { unsafe { Reg::new(self.address + 0xed14) } }
    pub const fn shpr2(self) -> Reg<Shpr2, RW> { unsafe { Reg::new(self.address + 0xed1c) } }
    pub const fn shpr3(self) -> Reg<Shpr3, RW> { unsafe { Reg::new(self.address + 0xed20) } }
    pub const fn shcsr(self) -> Reg<Shcsr, RW> { unsafe { Reg::new(self.address + 0xed24) } }
    pub const fn mpu_type(self) -> Reg<MpuType, R> { unsafe { Reg::new(self.address + 0xed90) } }
    pub const fn mpu_ctrl(self) -> Reg<MpuCtrl, RW> { unsafe { Reg::new(self.address + 0xed94) } }
    pub const fn mpu_rnr(self) -> Reg<MpuRnr, RW> { unsafe { Reg::new(self.address + 0xed98) } }
    pub const fn mpu_rbar(self) -> Reg<MpuRbar, RW> { unsafe { Reg::new(self.address + 0xed9c) } }
    pub const fn mpu_rasr(self) -> Reg<MpuRasr, RW> { unsafe { Reg::new(self.address + 0xeda0) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SystCsr(pub u32);

impl SystCsr {
    pub const fn enable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_enable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tickint(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tickint(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn clksource(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_clksource(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn countflag(self) -> bool { get(self.0, 16, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SystRvr(pub u32);

impl SystRvr {
    pub const fn reload(self) -> u32 { get(self.0, 0, 24) }
    pub const fn set_reload(&mut self, value: u32) { set(&mut self.0, 0, 24, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SystCvr(pub u32);

impl SystCvr {
    pub const fn current(self) -> u32 { get(self.0, 0, 24) }
    pub const fn set_current(&mut self, value: u32) { set(&mut self.0, 0, 24, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SystCalib(pub u32);

impl SystCalib {
    pub const fn tenms(self) -> u32 { get(self.0, 0, 24) }
    pub const fn skew(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn noref(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct NvicIpr0(pub u32);

impl NvicIpr0 {
    pub const fn ip_0(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_ip_0(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn ip_1(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_ip_1(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn ip_2(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_ip_2(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
    pub const fn ip_3(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_ip_3(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct NvicIpr1(pub u32);

impl NvicIpr1 {
    pub const fn ip_4(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_ip_4(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn ip_5(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_ip_5(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn ip_6(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_ip_6(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
    pub const fn ip_7(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_ip_7(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct NvicIpr2(pub u32);

impl NvicIpr2 {
    pub const fn ip_8(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_ip_8(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn ip_9(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_ip_9(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn ip_10(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_ip_10(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
    pub const fn ip_11(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_ip_11(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct NvicIpr3(pub u32);

impl NvicIpr3 {
    pub const fn ip_12(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_ip_12(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn ip_13(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_ip_13(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn ip_14(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_ip_14(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
    pub const fn ip_15(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_ip_15(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct NvicIpr4(pub u32);

impl NvicIpr4 {
    pub const fn ip_16(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_ip_16(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn ip_17(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_ip_17(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn ip_18(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_ip_18(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
    pub const fn ip_19(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_ip_19(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct NvicIpr5(pub u32);

impl NvicIpr5 {
    pub const fn ip_20(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_ip_20(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn ip_21(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_ip_21(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn ip_22(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_ip_22(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
    pub const fn ip_23(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_ip_23(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct NvicIpr6(pub u32);

impl NvicIpr6 {
    pub const fn ip_24(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_ip_24(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn ip_25(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_ip_25(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn ip_26(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_ip_26(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
    pub const fn ip_27(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_ip_27(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct NvicIpr7(pub u32);

impl NvicIpr7 {
    pub const fn ip_28(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_ip_28(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn ip_29(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_ip_29(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn ip_30(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_ip_30(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
    pub const fn ip_31(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_ip_31(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cpuid(pub u32);

impl Cpuid {
    pub const fn revision(self) -> u32 { get(self.0, 0, 4) }
    pub const fn partno(self) -> u32 { get(self.0, 4, 12) }
    pub const fn architecture(self) -> u32 { get(self.0, 16, 4) }
    pub const fn variant(self) -> u32 { get(self.0, 20, 4) }
    pub const fn implementer(self) -> u32 { get(self.0, 24, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Icsr(pub u32);

impl Icsr {
    pub const fn vectactive(self) -> u32 { get(self.0, 0, 9) }
    pub const fn vectpending(self) -> u32 { get(self.0, 12, 9) }
    pub const fn isrpending(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn isrpreempt(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn pendstclr(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_pendstclr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn pendstset(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_pendstset(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn pendsvclr(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_pendsvclr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn pendsvset(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_pendsvset(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn nmipendset(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_nmipendset(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Vtor(pub u32);

impl Vtor {
    pub const fn tbloff(self) -> u32 { get(self.0, 8, 24) }
    pub const fn set_tbloff(&mut self, value: u32) { set(&mut self.0, 8, 24, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Aircr(pub u32);

impl Aircr {
    pub const fn vectclractive(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_vectclractive(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn sysresetreq(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_sysresetreq(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn endianess(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn vectkey(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_vectkey(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Scr(pub u32);

impl Scr {
    pub const fn sleeponexit(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sleeponexit(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn sleepdeep(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_sleepdeep(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sevonpend(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_sevonpend(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ccr(pub u32);

impl Ccr {
    pub const fn unalign_trp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn stkalign(self) -> bool { get(self.0, 9, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Shpr2(pub u32);

impl Shpr2 {
    pub const fn pri_11(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_pri_11(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Shpr3(pub u32);

impl Shpr3 {
    pub const fn pri_14(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_pri_14(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
    pub const fn pri_15(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_pri_15(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Shcsr(pub u32);

impl Shcsr {
    pub const fn svcallpended(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_svcallpended(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MpuType(pub u32);

impl MpuType {
    pub const fn separate(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn dregion(self) -> u32 { get(self.0, 8, 8) }
    pub const fn iregion(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MpuCtrl(pub u32);

impl MpuCtrl {
    pub const fn enable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_enable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn hfnmiena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_hfnmiena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn privdefena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_privdefena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MpuRnr(pub u32);

impl MpuRnr {
    pub const fn region(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_region(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MpuRbar(pub u32);

impl MpuRbar {
    pub const fn region(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_region(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn valid(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_valid(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn addr(self) -> u32 { get(self.0, 8, 24) }
    pub const fn set_addr(&mut self, value: u32) { set(&mut self.0, 8, 24, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MpuRasr(pub u32);

impl MpuRasr {
    pub const fn enable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_enable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn size(self) -> u32 { get(self.0, 1, 5) }
    pub const fn set_size(&mut self, value: u32) { set(&mut self.0, 1, 5, value) }
    pub const fn srd(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_srd(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn attrs(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_attrs(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

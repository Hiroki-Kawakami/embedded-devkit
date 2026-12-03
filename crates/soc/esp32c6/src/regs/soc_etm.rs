/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/soc_etm_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct SocEtm {
    address: usize,
}

impl SocEtm {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn ch_ena_ad0(self) -> Reg<ChEnaAd0, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn ch_ena_ad0_set(self) -> Reg<ChEnaAd0Set, W> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn ch_ena_ad0_clr(self) -> Reg<ChEnaAd0Clr, W> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn ch_ena_ad1(self) -> Reg<ChEnaAd1, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn ch_ena_ad1_set(self) -> Reg<ChEnaAd1Set, W> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn ch_ena_ad1_clr(self) -> Reg<ChEnaAd1Clr, W> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn ch_evt_id(self, n: usize) -> Reg<ChEvtId, RW> { assert!(n < 50); unsafe { Reg::new(self.address + 0x18 + n * 0x8) } }
    pub const fn ch_task_id(self, n: usize) -> Reg<ChTaskId, RW> { assert!(n < 50); unsafe { Reg::new(self.address + 0x1c + n * 0x8) } }
    pub const fn clk_en(self) -> Reg<ClkEn, RW> { unsafe { Reg::new(self.address + 0x1a8) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x1ac) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChEnaAd0(pub u32);

impl ChEnaAd0 {
    pub const fn ch_ena0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch_ena0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch_ena1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch_ena1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch_ena2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ch_ena2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ch_ena3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ch_ena3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ch_ena4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ch_ena4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ch_ena5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ch_ena5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ch_ena6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ch_ena6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ch_ena7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ch_ena7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ch_ena8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ch_ena8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ch_ena9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ch_ena9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ch_ena10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ch_ena10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ch_ena11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ch_ena11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ch_ena12(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_ch_ena12(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn ch_ena13(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ch_ena13(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ch_ena14(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ch_ena14(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ch_ena15(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_ch_ena15(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn ch_ena16(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ch_ena16(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ch_ena17(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_ch_ena17(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn ch_ena18(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_ch_ena18(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn ch_ena19(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_ch_ena19(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn ch_ena20(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_ch_ena20(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn ch_ena21(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_ch_ena21(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn ch_ena22(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_ch_ena22(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn ch_ena23(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_ch_ena23(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn ch_ena24(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_ch_ena24(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn ch_ena25(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_ch_ena25(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn ch_ena26(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_ch_ena26(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn ch_ena27(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_ch_ena27(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn ch_ena28(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_ch_ena28(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn ch_ena29(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_ch_ena29(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn ch_ena30(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_ch_ena30(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ch_ena31(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ch_ena31(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChEnaAd0Set(pub u32);

impl ChEnaAd0Set {
    pub const fn set_ch_set0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_ch_set1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_ch_set2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_ch_set3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_ch_set4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_ch_set5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_ch_set6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_ch_set7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_ch_set8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_ch_set9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_ch_set10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_ch_set11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_ch_set12(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_ch_set13(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_ch_set14(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_ch_set15(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_ch_set16(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_ch_set17(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_ch_set18(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_ch_set19(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_ch_set20(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_ch_set21(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_ch_set22(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_ch_set23(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_ch_set24(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_ch_set25(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_ch_set26(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_ch_set27(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_ch_set28(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_ch_set29(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_ch_set30(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_ch_set31(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChEnaAd0Clr(pub u32);

impl ChEnaAd0Clr {
    pub const fn set_ch_clr0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_ch_clr1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_ch_clr2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_ch_clr3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_ch_clr4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_ch_clr5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_ch_clr6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_ch_clr7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_ch_clr8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_ch_clr9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_ch_clr10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_ch_clr11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_ch_clr12(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_ch_clr13(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_ch_clr14(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_ch_clr15(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_ch_clr16(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_ch_clr17(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_ch_clr18(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_ch_clr19(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_ch_clr20(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_ch_clr21(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_ch_clr22(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_ch_clr23(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_ch_clr24(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_ch_clr25(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_ch_clr26(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_ch_clr27(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_ch_clr28(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_ch_clr29(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_ch_clr30(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_ch_clr31(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChEnaAd1(pub u32);

impl ChEnaAd1 {
    pub const fn ch_ena32(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch_ena32(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch_ena33(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch_ena33(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch_ena34(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ch_ena34(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ch_ena35(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ch_ena35(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ch_ena36(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ch_ena36(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ch_ena37(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ch_ena37(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ch_ena38(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ch_ena38(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ch_ena39(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ch_ena39(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ch_ena40(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ch_ena40(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ch_ena41(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ch_ena41(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ch_ena42(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ch_ena42(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ch_ena43(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ch_ena43(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ch_ena44(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_ch_ena44(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn ch_ena45(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ch_ena45(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ch_ena46(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ch_ena46(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ch_ena47(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_ch_ena47(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn ch_ena48(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ch_ena48(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ch_ena49(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_ch_ena49(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChEnaAd1Set(pub u32);

impl ChEnaAd1Set {
    pub const fn set_ch_set32(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_ch_set33(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_ch_set34(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_ch_set35(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_ch_set36(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_ch_set37(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_ch_set38(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_ch_set39(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_ch_set40(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_ch_set41(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_ch_set42(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_ch_set43(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_ch_set44(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_ch_set45(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_ch_set46(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_ch_set47(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_ch_set48(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_ch_set49(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChEnaAd1Clr(pub u32);

impl ChEnaAd1Clr {
    pub const fn set_ch_clr32(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_ch_clr33(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_ch_clr34(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_ch_clr35(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_ch_clr36(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_ch_clr37(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_ch_clr38(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_ch_clr39(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_ch_clr40(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_ch_clr41(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_ch_clr42(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_ch_clr43(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_ch_clr44(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_ch_clr45(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_ch_clr46(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_ch_clr47(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_ch_clr48(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_ch_clr49(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChEvtId(pub u32);

impl ChEvtId {
    pub const fn ch_evt_id(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_ch_evt_id(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChTaskId(pub u32);

impl ChTaskId {
    pub const fn ch_task_id(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_ch_task_id(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkEn(pub u32);

impl ClkEn {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

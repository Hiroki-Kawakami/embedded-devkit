/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/soc_etm_reg.h of ESP-IDF v6.1.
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
    pub const fn evt_st0(self) -> Reg<EvtSt0, RW> { unsafe { Reg::new(self.address + 0x1a8) } }
    pub const fn evt_st0_clr(self) -> Reg<EvtSt0Clr, W> { unsafe { Reg::new(self.address + 0x1ac) } }
    pub const fn evt_st1(self) -> Reg<EvtSt1, RW> { unsafe { Reg::new(self.address + 0x1b0) } }
    pub const fn evt_st1_clr(self) -> Reg<EvtSt1Clr, W> { unsafe { Reg::new(self.address + 0x1b4) } }
    pub const fn evt_st2(self) -> Reg<EvtSt2, RW> { unsafe { Reg::new(self.address + 0x1b8) } }
    pub const fn evt_st2_clr(self) -> Reg<EvtSt2Clr, W> { unsafe { Reg::new(self.address + 0x1bc) } }
    pub const fn evt_st3(self) -> Reg<EvtSt3, RW> { unsafe { Reg::new(self.address + 0x1c0) } }
    pub const fn evt_st3_clr(self) -> Reg<EvtSt3Clr, W> { unsafe { Reg::new(self.address + 0x1c4) } }
    pub const fn evt_st4(self) -> Reg<EvtSt4, RW> { unsafe { Reg::new(self.address + 0x1c8) } }
    pub const fn evt_st4_clr(self) -> Reg<EvtSt4Clr, W> { unsafe { Reg::new(self.address + 0x1cc) } }
    pub const fn evt_st5(self) -> Reg<EvtSt5, RW> { unsafe { Reg::new(self.address + 0x1d0) } }
    pub const fn evt_st5_clr(self) -> Reg<EvtSt5Clr, W> { unsafe { Reg::new(self.address + 0x1d4) } }
    pub const fn evt_st6(self) -> Reg<EvtSt6, RW> { unsafe { Reg::new(self.address + 0x1d8) } }
    pub const fn evt_st6_clr(self) -> Reg<EvtSt6Clr, W> { unsafe { Reg::new(self.address + 0x1dc) } }
    pub const fn evt_st7(self) -> Reg<EvtSt7, RW> { unsafe { Reg::new(self.address + 0x1e0) } }
    pub const fn evt_st7_clr(self) -> Reg<EvtSt7Clr, W> { unsafe { Reg::new(self.address + 0x1e4) } }
    pub const fn task_st0(self) -> Reg<TaskSt0, RW> { unsafe { Reg::new(self.address + 0x1e8) } }
    pub const fn task_st0_clr(self) -> Reg<TaskSt0Clr, W> { unsafe { Reg::new(self.address + 0x1ec) } }
    pub const fn task_st1(self) -> Reg<TaskSt1, RW> { unsafe { Reg::new(self.address + 0x1f0) } }
    pub const fn task_st1_clr(self) -> Reg<TaskSt1Clr, W> { unsafe { Reg::new(self.address + 0x1f4) } }
    pub const fn task_st2(self) -> Reg<TaskSt2, RW> { unsafe { Reg::new(self.address + 0x1f8) } }
    pub const fn task_st2_clr(self) -> Reg<TaskSt2Clr, W> { unsafe { Reg::new(self.address + 0x1fc) } }
    pub const fn task_st3(self) -> Reg<TaskSt3, RW> { unsafe { Reg::new(self.address + 0x200) } }
    pub const fn task_st3_clr(self) -> Reg<TaskSt3Clr, W> { unsafe { Reg::new(self.address + 0x204) } }
    pub const fn task_st4(self) -> Reg<TaskSt4, RW> { unsafe { Reg::new(self.address + 0x208) } }
    pub const fn task_st4_clr(self) -> Reg<TaskSt4Clr, W> { unsafe { Reg::new(self.address + 0x20c) } }
    pub const fn task_st5(self) -> Reg<TaskSt5, RW> { unsafe { Reg::new(self.address + 0x210) } }
    pub const fn task_st5_clr(self) -> Reg<TaskSt5Clr, W> { unsafe { Reg::new(self.address + 0x214) } }
    pub const fn task_st6(self) -> Reg<TaskSt6, RW> { unsafe { Reg::new(self.address + 0x218) } }
    pub const fn task_st6_clr(self) -> Reg<TaskSt6Clr, W> { unsafe { Reg::new(self.address + 0x21c) } }
    pub const fn clk_en(self) -> Reg<ClkEn, RW> { unsafe { Reg::new(self.address + 0x220) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x224) } }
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
pub struct EvtSt0(pub u32);

impl EvtSt0 {
    pub const fn gpio_evt_ch0_rise_edge_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio_evt_ch0_rise_edge_st(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio_evt_ch1_rise_edge_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio_evt_ch1_rise_edge_st(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio_evt_ch2_rise_edge_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio_evt_ch2_rise_edge_st(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio_evt_ch3_rise_edge_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio_evt_ch3_rise_edge_st(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio_evt_ch4_rise_edge_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio_evt_ch4_rise_edge_st(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio_evt_ch5_rise_edge_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio_evt_ch5_rise_edge_st(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio_evt_ch6_rise_edge_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio_evt_ch6_rise_edge_st(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio_evt_ch7_rise_edge_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio_evt_ch7_rise_edge_st(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio_evt_ch0_fall_edge_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio_evt_ch0_fall_edge_st(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio_evt_ch1_fall_edge_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio_evt_ch1_fall_edge_st(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio_evt_ch2_fall_edge_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio_evt_ch2_fall_edge_st(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio_evt_ch3_fall_edge_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio_evt_ch3_fall_edge_st(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio_evt_ch4_fall_edge_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio_evt_ch4_fall_edge_st(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio_evt_ch5_fall_edge_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio_evt_ch5_fall_edge_st(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio_evt_ch6_fall_edge_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio_evt_ch6_fall_edge_st(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio_evt_ch7_fall_edge_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio_evt_ch7_fall_edge_st(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio_evt_ch0_any_edge_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio_evt_ch0_any_edge_st(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio_evt_ch1_any_edge_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio_evt_ch1_any_edge_st(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio_evt_ch2_any_edge_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio_evt_ch2_any_edge_st(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio_evt_ch3_any_edge_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio_evt_ch3_any_edge_st(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio_evt_ch4_any_edge_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio_evt_ch4_any_edge_st(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio_evt_ch5_any_edge_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio_evt_ch5_any_edge_st(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio_evt_ch6_any_edge_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio_evt_ch6_any_edge_st(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio_evt_ch7_any_edge_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio_evt_ch7_any_edge_st(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn gpio_evt_zero_det_pos0_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_gpio_evt_zero_det_pos0_st(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio_evt_zero_det_neg0_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio_evt_zero_det_neg0_st(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn gpio_evt_zero_det_pos1_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_gpio_evt_zero_det_pos1_st(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn gpio_evt_zero_det_neg1_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_gpio_evt_zero_det_neg1_st(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn ledc_evt_duty_chng_end_ch0_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_ledc_evt_duty_chng_end_ch0_st(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn ledc_evt_duty_chng_end_ch1_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_ledc_evt_duty_chng_end_ch1_st(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn ledc_evt_duty_chng_end_ch2_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_ledc_evt_duty_chng_end_ch2_st(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ledc_evt_duty_chng_end_ch3_st(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ledc_evt_duty_chng_end_ch3_st(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EvtSt0Clr(pub u32);

impl EvtSt0Clr {
    pub const fn set_gpio_evt_ch0_rise_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_gpio_evt_ch1_rise_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_gpio_evt_ch2_rise_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_gpio_evt_ch3_rise_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_gpio_evt_ch4_rise_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_gpio_evt_ch5_rise_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_gpio_evt_ch6_rise_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_gpio_evt_ch7_rise_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_gpio_evt_ch0_fall_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_gpio_evt_ch1_fall_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_gpio_evt_ch2_fall_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_gpio_evt_ch3_fall_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_gpio_evt_ch4_fall_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_gpio_evt_ch5_fall_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_gpio_evt_ch6_fall_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_gpio_evt_ch7_fall_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_gpio_evt_ch0_any_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_gpio_evt_ch1_any_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_gpio_evt_ch2_any_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_gpio_evt_ch3_any_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_gpio_evt_ch4_any_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_gpio_evt_ch5_any_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_gpio_evt_ch6_any_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_gpio_evt_ch7_any_edge_st_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_gpio_evt_zero_det_pos0_st_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_gpio_evt_zero_det_neg0_st_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_gpio_evt_zero_det_pos1_st_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_gpio_evt_zero_det_neg1_st_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_ledc_evt_duty_chng_end_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_ledc_evt_duty_chng_end_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_ledc_evt_duty_chng_end_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_ledc_evt_duty_chng_end_ch3_st_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EvtSt1(pub u32);

impl EvtSt1 {
    pub const fn ledc_evt_duty_chng_end_ch4_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ledc_evt_duty_chng_end_ch4_st(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ledc_evt_duty_chng_end_ch5_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ledc_evt_duty_chng_end_ch5_st(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ledc_evt_duty_chng_end_ch6_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ledc_evt_duty_chng_end_ch6_st(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ledc_evt_duty_chng_end_ch7_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ledc_evt_duty_chng_end_ch7_st(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ledc_evt_ovf_cnt_pls_ch0_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ledc_evt_ovf_cnt_pls_ch0_st(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ledc_evt_ovf_cnt_pls_ch1_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ledc_evt_ovf_cnt_pls_ch1_st(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ledc_evt_ovf_cnt_pls_ch2_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ledc_evt_ovf_cnt_pls_ch2_st(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ledc_evt_ovf_cnt_pls_ch3_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ledc_evt_ovf_cnt_pls_ch3_st(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ledc_evt_ovf_cnt_pls_ch4_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ledc_evt_ovf_cnt_pls_ch4_st(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ledc_evt_ovf_cnt_pls_ch5_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ledc_evt_ovf_cnt_pls_ch5_st(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ledc_evt_ovf_cnt_pls_ch6_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ledc_evt_ovf_cnt_pls_ch6_st(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ledc_evt_ovf_cnt_pls_ch7_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ledc_evt_ovf_cnt_pls_ch7_st(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ledc_evt_time_ovf_timer0_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_ledc_evt_time_ovf_timer0_st(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn ledc_evt_time_ovf_timer1_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ledc_evt_time_ovf_timer1_st(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ledc_evt_time_ovf_timer2_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ledc_evt_time_ovf_timer2_st(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ledc_evt_time_ovf_timer3_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_ledc_evt_time_ovf_timer3_st(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn ledc_evt_timer0_cmp_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ledc_evt_timer0_cmp_st(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ledc_evt_timer1_cmp_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_ledc_evt_timer1_cmp_st(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn ledc_evt_timer2_cmp_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_ledc_evt_timer2_cmp_st(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn ledc_evt_timer3_cmp_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_ledc_evt_timer3_cmp_st(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn tg0_evt_cnt_cmp_timer0_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_tg0_evt_cnt_cmp_timer0_st(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn tg0_evt_cnt_cmp_timer1_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_tg0_evt_cnt_cmp_timer1_st(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn tg1_evt_cnt_cmp_timer0_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_tg1_evt_cnt_cmp_timer0_st(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn tg1_evt_cnt_cmp_timer1_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_tg1_evt_cnt_cmp_timer1_st(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn systimer_evt_cnt_cmp0_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_systimer_evt_cnt_cmp0_st(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn systimer_evt_cnt_cmp1_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_systimer_evt_cnt_cmp1_st(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn systimer_evt_cnt_cmp2_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_systimer_evt_cnt_cmp2_st(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn mcpwm0_evt_timer0_stop_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_mcpwm0_evt_timer0_stop_st(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn mcpwm0_evt_timer1_stop_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_mcpwm0_evt_timer1_stop_st(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn mcpwm0_evt_timer2_stop_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_mcpwm0_evt_timer2_stop_st(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn mcpwm0_evt_timer0_tez_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_mcpwm0_evt_timer0_tez_st(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn mcpwm0_evt_timer1_tez_st(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_mcpwm0_evt_timer1_tez_st(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EvtSt1Clr(pub u32);

impl EvtSt1Clr {
    pub const fn set_ledc_evt_duty_chng_end_ch4_st_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_ledc_evt_duty_chng_end_ch5_st_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_ledc_evt_duty_chng_end_ch6_st_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_ledc_evt_duty_chng_end_ch7_st_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_ledc_evt_ovf_cnt_pls_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_ledc_evt_ovf_cnt_pls_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_ledc_evt_ovf_cnt_pls_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_ledc_evt_ovf_cnt_pls_ch3_st_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_ledc_evt_ovf_cnt_pls_ch4_st_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_ledc_evt_ovf_cnt_pls_ch5_st_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_ledc_evt_ovf_cnt_pls_ch6_st_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_ledc_evt_ovf_cnt_pls_ch7_st_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_ledc_evt_time_ovf_timer0_st_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_ledc_evt_time_ovf_timer1_st_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_ledc_evt_time_ovf_timer2_st_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_ledc_evt_time_ovf_timer3_st_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_ledc_evt_timer0_cmp_st_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_ledc_evt_timer1_cmp_st_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_ledc_evt_timer2_cmp_st_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_ledc_evt_timer3_cmp_st_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_tg0_evt_cnt_cmp_timer0_st_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_tg0_evt_cnt_cmp_timer1_st_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_tg1_evt_cnt_cmp_timer0_st_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_tg1_evt_cnt_cmp_timer1_st_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_systimer_evt_cnt_cmp0_st_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_systimer_evt_cnt_cmp1_st_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_systimer_evt_cnt_cmp2_st_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_mcpwm0_evt_timer0_stop_st_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_mcpwm0_evt_timer1_stop_st_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_mcpwm0_evt_timer2_stop_st_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_mcpwm0_evt_timer0_tez_st_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_mcpwm0_evt_timer1_tez_st_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EvtSt2(pub u32);

impl EvtSt2 {
    pub const fn mcpwm0_evt_timer2_tez_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mcpwm0_evt_timer2_tez_st(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mcpwm0_evt_timer0_tep_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mcpwm0_evt_timer0_tep_st(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mcpwm0_evt_timer1_tep_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mcpwm0_evt_timer1_tep_st(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn mcpwm0_evt_timer2_tep_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_mcpwm0_evt_timer2_tep_st(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mcpwm0_evt_op0_tea_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_mcpwm0_evt_op0_tea_st(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn mcpwm0_evt_op1_tea_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_mcpwm0_evt_op1_tea_st(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn mcpwm0_evt_op2_tea_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_mcpwm0_evt_op2_tea_st(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn mcpwm0_evt_op0_teb_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_mcpwm0_evt_op0_teb_st(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn mcpwm0_evt_op1_teb_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_mcpwm0_evt_op1_teb_st(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn mcpwm0_evt_op2_teb_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_mcpwm0_evt_op2_teb_st(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn mcpwm0_evt_f0_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_mcpwm0_evt_f0_st(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn mcpwm0_evt_f1_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_mcpwm0_evt_f1_st(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn mcpwm0_evt_f2_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_mcpwm0_evt_f2_st(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn mcpwm0_evt_f0_clr_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_mcpwm0_evt_f0_clr_st(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn mcpwm0_evt_f1_clr_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_mcpwm0_evt_f1_clr_st(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn mcpwm0_evt_f2_clr_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_mcpwm0_evt_f2_clr_st(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn mcpwm0_evt_tz0_cbc_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_mcpwm0_evt_tz0_cbc_st(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn mcpwm0_evt_tz1_cbc_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_mcpwm0_evt_tz1_cbc_st(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn mcpwm0_evt_tz2_cbc_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_mcpwm0_evt_tz2_cbc_st(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn mcpwm0_evt_tz0_ost_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_mcpwm0_evt_tz0_ost_st(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn mcpwm0_evt_tz1_ost_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_mcpwm0_evt_tz1_ost_st(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn mcpwm0_evt_tz2_ost_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_mcpwm0_evt_tz2_ost_st(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn mcpwm0_evt_cap0_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_mcpwm0_evt_cap0_st(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn mcpwm0_evt_cap1_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_mcpwm0_evt_cap1_st(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn mcpwm0_evt_cap2_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_mcpwm0_evt_cap2_st(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn mcpwm0_evt_op0_tee1_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_mcpwm0_evt_op0_tee1_st(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn mcpwm0_evt_op1_tee1_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_mcpwm0_evt_op1_tee1_st(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn mcpwm0_evt_op2_tee1_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_mcpwm0_evt_op2_tee1_st(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn mcpwm0_evt_op0_tee2_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_mcpwm0_evt_op0_tee2_st(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn mcpwm0_evt_op1_tee2_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_mcpwm0_evt_op1_tee2_st(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn mcpwm0_evt_op2_tee2_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_mcpwm0_evt_op2_tee2_st(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn mcpwm1_evt_timer0_stop_st(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_mcpwm1_evt_timer0_stop_st(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EvtSt2Clr(pub u32);

impl EvtSt2Clr {
    pub const fn set_mcpwm0_evt_timer2_tez_st_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_mcpwm0_evt_timer0_tep_st_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_mcpwm0_evt_timer1_tep_st_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_mcpwm0_evt_timer2_tep_st_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_mcpwm0_evt_op0_tea_st_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_mcpwm0_evt_op1_tea_st_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_mcpwm0_evt_op2_tea_st_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_mcpwm0_evt_op0_teb_st_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_mcpwm0_evt_op1_teb_st_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_mcpwm0_evt_op2_teb_st_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_mcpwm0_evt_f0_st_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_mcpwm0_evt_f1_st_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_mcpwm0_evt_f2_st_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_mcpwm0_evt_f0_clr_st_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_mcpwm0_evt_f1_clr_st_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_mcpwm0_evt_f2_clr_st_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_mcpwm0_evt_tz0_cbc_st_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_mcpwm0_evt_tz1_cbc_st_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_mcpwm0_evt_tz2_cbc_st_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_mcpwm0_evt_tz0_ost_st_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_mcpwm0_evt_tz1_ost_st_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_mcpwm0_evt_tz2_ost_st_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_mcpwm0_evt_cap0_st_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_mcpwm0_evt_cap1_st_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_mcpwm0_evt_cap2_st_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_mcpwm0_evt_op0_tee1_st_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_mcpwm0_evt_op1_tee1_st_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_mcpwm0_evt_op2_tee1_st_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_mcpwm0_evt_op0_tee2_st_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_mcpwm0_evt_op1_tee2_st_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_mcpwm0_evt_op2_tee2_st_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_mcpwm1_evt_timer0_stop_st_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EvtSt3(pub u32);

impl EvtSt3 {
    pub const fn mcpwm1_evt_timer1_stop_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mcpwm1_evt_timer1_stop_st(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mcpwm1_evt_timer2_stop_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mcpwm1_evt_timer2_stop_st(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mcpwm1_evt_timer0_tez_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mcpwm1_evt_timer0_tez_st(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn mcpwm1_evt_timer1_tez_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_mcpwm1_evt_timer1_tez_st(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mcpwm1_evt_timer2_tez_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_mcpwm1_evt_timer2_tez_st(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn mcpwm1_evt_timer0_tep_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_mcpwm1_evt_timer0_tep_st(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn mcpwm1_evt_timer1_tep_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_mcpwm1_evt_timer1_tep_st(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn mcpwm1_evt_timer2_tep_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_mcpwm1_evt_timer2_tep_st(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn mcpwm1_evt_op0_tea_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_mcpwm1_evt_op0_tea_st(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn mcpwm1_evt_op1_tea_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_mcpwm1_evt_op1_tea_st(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn mcpwm1_evt_op2_tea_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_mcpwm1_evt_op2_tea_st(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn mcpwm1_evt_op0_teb_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_mcpwm1_evt_op0_teb_st(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn mcpwm1_evt_op1_teb_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_mcpwm1_evt_op1_teb_st(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn mcpwm1_evt_op2_teb_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_mcpwm1_evt_op2_teb_st(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn mcpwm1_evt_f0_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_mcpwm1_evt_f0_st(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn mcpwm1_evt_f1_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_mcpwm1_evt_f1_st(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn mcpwm1_evt_f2_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_mcpwm1_evt_f2_st(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn mcpwm1_evt_f0_clr_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_mcpwm1_evt_f0_clr_st(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn mcpwm1_evt_f1_clr_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_mcpwm1_evt_f1_clr_st(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn mcpwm1_evt_f2_clr_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_mcpwm1_evt_f2_clr_st(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn mcpwm1_evt_tz0_cbc_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_mcpwm1_evt_tz0_cbc_st(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn mcpwm1_evt_tz1_cbc_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_mcpwm1_evt_tz1_cbc_st(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn mcpwm1_evt_tz2_cbc_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_mcpwm1_evt_tz2_cbc_st(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn mcpwm1_evt_tz0_ost_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_mcpwm1_evt_tz0_ost_st(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn mcpwm1_evt_tz1_ost_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_mcpwm1_evt_tz1_ost_st(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn mcpwm1_evt_tz2_ost_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_mcpwm1_evt_tz2_ost_st(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn mcpwm1_evt_cap0_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_mcpwm1_evt_cap0_st(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn mcpwm1_evt_cap1_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_mcpwm1_evt_cap1_st(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn mcpwm1_evt_cap2_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_mcpwm1_evt_cap2_st(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn mcpwm1_evt_op0_tee1_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_mcpwm1_evt_op0_tee1_st(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn mcpwm1_evt_op1_tee1_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_mcpwm1_evt_op1_tee1_st(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn mcpwm1_evt_op2_tee1_st(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_mcpwm1_evt_op2_tee1_st(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EvtSt3Clr(pub u32);

impl EvtSt3Clr {
    pub const fn set_mcpwm1_evt_timer1_stop_st_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_mcpwm1_evt_timer2_stop_st_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_mcpwm1_evt_timer0_tez_st_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_mcpwm1_evt_timer1_tez_st_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_mcpwm1_evt_timer2_tez_st_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_mcpwm1_evt_timer0_tep_st_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_mcpwm1_evt_timer1_tep_st_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_mcpwm1_evt_timer2_tep_st_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_mcpwm1_evt_op0_tea_st_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_mcpwm1_evt_op1_tea_st_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_mcpwm1_evt_op2_tea_st_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_mcpwm1_evt_op0_teb_st_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_mcpwm1_evt_op1_teb_st_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_mcpwm1_evt_op2_teb_st_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_mcpwm1_evt_f0_st_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_mcpwm1_evt_f1_st_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_mcpwm1_evt_f2_st_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_mcpwm1_evt_f0_clr_st_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_mcpwm1_evt_f1_clr_st_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_mcpwm1_evt_f2_clr_st_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_mcpwm1_evt_tz0_cbc_st_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_mcpwm1_evt_tz1_cbc_st_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_mcpwm1_evt_tz2_cbc_st_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_mcpwm1_evt_tz0_ost_st_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_mcpwm1_evt_tz1_ost_st_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_mcpwm1_evt_tz2_ost_st_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_mcpwm1_evt_cap0_st_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_mcpwm1_evt_cap1_st_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_mcpwm1_evt_cap2_st_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_mcpwm1_evt_op0_tee1_st_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_mcpwm1_evt_op1_tee1_st_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_mcpwm1_evt_op2_tee1_st_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EvtSt4(pub u32);

impl EvtSt4 {
    pub const fn mcpwm1_evt_op0_tee2_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mcpwm1_evt_op0_tee2_st(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mcpwm1_evt_op1_tee2_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mcpwm1_evt_op1_tee2_st(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mcpwm1_evt_op2_tee2_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mcpwm1_evt_op2_tee2_st(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn adc_evt_conv_cmplt0_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_adc_evt_conv_cmplt0_st(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn adc_evt_eq_above_thresh0_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_adc_evt_eq_above_thresh0_st(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn adc_evt_eq_above_thresh1_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_adc_evt_eq_above_thresh1_st(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn adc_evt_eq_below_thresh0_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_adc_evt_eq_below_thresh0_st(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn adc_evt_eq_below_thresh1_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_adc_evt_eq_below_thresh1_st(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn adc_evt_result_done0_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_adc_evt_result_done0_st(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn adc_evt_stopped0_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_adc_evt_stopped0_st(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn adc_evt_started0_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_adc_evt_started0_st(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn regdma_evt_done0_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_regdma_evt_done0_st(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn regdma_evt_done1_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_regdma_evt_done1_st(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn regdma_evt_done2_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_regdma_evt_done2_st(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn regdma_evt_done3_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_regdma_evt_done3_st(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn regdma_evt_err0_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_regdma_evt_err0_st(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn regdma_evt_err1_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_regdma_evt_err1_st(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn regdma_evt_err2_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_regdma_evt_err2_st(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn regdma_evt_err3_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_regdma_evt_err3_st(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn tmpsnsr_evt_over_limit_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_tmpsnsr_evt_over_limit_st(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn i2s0_evt_rx_done_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_i2s0_evt_rx_done_st(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn i2s0_evt_tx_done_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_i2s0_evt_tx_done_st(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn i2s0_evt_x_words_received_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_i2s0_evt_x_words_received_st(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn i2s0_evt_x_words_sent_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_i2s0_evt_x_words_sent_st(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn i2s1_evt_rx_done_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_i2s1_evt_rx_done_st(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn i2s1_evt_tx_done_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_i2s1_evt_tx_done_st(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn i2s1_evt_x_words_received_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_i2s1_evt_x_words_received_st(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn i2s1_evt_x_words_sent_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_i2s1_evt_x_words_sent_st(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn i2s2_evt_rx_done_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_i2s2_evt_rx_done_st(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn i2s2_evt_tx_done_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_i2s2_evt_tx_done_st(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn i2s2_evt_x_words_received_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_i2s2_evt_x_words_received_st(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn i2s2_evt_x_words_sent_st(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_i2s2_evt_x_words_sent_st(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EvtSt4Clr(pub u32);

impl EvtSt4Clr {
    pub const fn set_mcpwm1_evt_op0_tee2_st_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_mcpwm1_evt_op1_tee2_st_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_mcpwm1_evt_op2_tee2_st_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_adc_evt_conv_cmplt0_st_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_adc_evt_eq_above_thresh0_st_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_adc_evt_eq_above_thresh1_st_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_adc_evt_eq_below_thresh0_st_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_adc_evt_eq_below_thresh1_st_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_adc_evt_result_done0_st_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_adc_evt_stopped0_st_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_adc_evt_started0_st_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_regdma_evt_done0_st_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_regdma_evt_done1_st_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_regdma_evt_done2_st_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_regdma_evt_done3_st_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_regdma_evt_err0_st_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_regdma_evt_err1_st_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_regdma_evt_err2_st_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_regdma_evt_err3_st_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_tmpsnsr_evt_over_limit_st_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_i2s0_evt_rx_done_st_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_i2s0_evt_tx_done_st_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_i2s0_evt_x_words_received_st_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_i2s0_evt_x_words_sent_st_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_i2s1_evt_rx_done_st_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_i2s1_evt_tx_done_st_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_i2s1_evt_x_words_received_st_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_i2s1_evt_x_words_sent_st_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_i2s2_evt_rx_done_st_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_i2s2_evt_tx_done_st_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_i2s2_evt_x_words_received_st_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_i2s2_evt_x_words_sent_st_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EvtSt5(pub u32);

impl EvtSt5 {
    pub const fn ulp_evt_err_intr_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ulp_evt_err_intr_st(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ulp_evt_halt_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ulp_evt_halt_st(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ulp_evt_start_intr_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ulp_evt_start_intr_st(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn rtc_evt_tick_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_rtc_evt_tick_st(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn rtc_evt_ovf_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_rtc_evt_ovf_st(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn rtc_evt_cmp_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_rtc_evt_cmp_st(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn pdma_ahb_evt_in_done_ch0_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_pdma_ahb_evt_in_done_ch0_st(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn pdma_ahb_evt_in_done_ch1_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_pdma_ahb_evt_in_done_ch1_st(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn pdma_ahb_evt_in_done_ch2_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_pdma_ahb_evt_in_done_ch2_st(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn pdma_ahb_evt_in_suc_eof_ch0_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_pdma_ahb_evt_in_suc_eof_ch0_st(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn pdma_ahb_evt_in_suc_eof_ch1_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_pdma_ahb_evt_in_suc_eof_ch1_st(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn pdma_ahb_evt_in_suc_eof_ch2_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_pdma_ahb_evt_in_suc_eof_ch2_st(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn pdma_ahb_evt_in_fifo_empty_ch0_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_pdma_ahb_evt_in_fifo_empty_ch0_st(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn pdma_ahb_evt_in_fifo_empty_ch1_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_pdma_ahb_evt_in_fifo_empty_ch1_st(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn pdma_ahb_evt_in_fifo_empty_ch2_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_pdma_ahb_evt_in_fifo_empty_ch2_st(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn pdma_ahb_evt_in_fifo_full_ch0_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_pdma_ahb_evt_in_fifo_full_ch0_st(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn pdma_ahb_evt_in_fifo_full_ch1_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_pdma_ahb_evt_in_fifo_full_ch1_st(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn pdma_ahb_evt_in_fifo_full_ch2_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_pdma_ahb_evt_in_fifo_full_ch2_st(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn pdma_ahb_evt_out_done_ch0_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_pdma_ahb_evt_out_done_ch0_st(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn pdma_ahb_evt_out_done_ch1_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_pdma_ahb_evt_out_done_ch1_st(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn pdma_ahb_evt_out_done_ch2_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_pdma_ahb_evt_out_done_ch2_st(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn pdma_ahb_evt_out_eof_ch0_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_pdma_ahb_evt_out_eof_ch0_st(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn pdma_ahb_evt_out_eof_ch1_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_pdma_ahb_evt_out_eof_ch1_st(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn pdma_ahb_evt_out_eof_ch2_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_pdma_ahb_evt_out_eof_ch2_st(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn pdma_ahb_evt_out_total_eof_ch0_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_pdma_ahb_evt_out_total_eof_ch0_st(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn pdma_ahb_evt_out_total_eof_ch1_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_pdma_ahb_evt_out_total_eof_ch1_st(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn pdma_ahb_evt_out_total_eof_ch2_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_pdma_ahb_evt_out_total_eof_ch2_st(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn pdma_ahb_evt_out_fifo_empty_ch0_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_pdma_ahb_evt_out_fifo_empty_ch0_st(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn pdma_ahb_evt_out_fifo_empty_ch1_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_pdma_ahb_evt_out_fifo_empty_ch1_st(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn pdma_ahb_evt_out_fifo_empty_ch2_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_pdma_ahb_evt_out_fifo_empty_ch2_st(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn pdma_ahb_evt_out_fifo_full_ch0_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_pdma_ahb_evt_out_fifo_full_ch0_st(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn pdma_ahb_evt_out_fifo_full_ch1_st(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_pdma_ahb_evt_out_fifo_full_ch1_st(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EvtSt5Clr(pub u32);

impl EvtSt5Clr {
    pub const fn set_ulp_evt_err_intr_st_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_ulp_evt_halt_st_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_ulp_evt_start_intr_st_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_rtc_evt_tick_st_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_rtc_evt_ovf_st_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_rtc_evt_cmp_st_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_in_done_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_in_done_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_in_done_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_in_suc_eof_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_in_suc_eof_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_in_suc_eof_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_in_fifo_empty_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_in_fifo_empty_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_in_fifo_empty_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_in_fifo_full_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_in_fifo_full_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_in_fifo_full_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_out_done_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_out_done_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_out_done_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_out_eof_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_out_eof_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_out_eof_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_out_total_eof_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_out_total_eof_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_out_total_eof_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_out_fifo_empty_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_out_fifo_empty_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_out_fifo_empty_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_out_fifo_full_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_pdma_ahb_evt_out_fifo_full_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EvtSt6(pub u32);

impl EvtSt6 {
    pub const fn pdma_ahb_evt_out_fifo_full_ch2_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_pdma_ahb_evt_out_fifo_full_ch2_st(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn pdma_axi_evt_in_done_ch0_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_pdma_axi_evt_in_done_ch0_st(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn pdma_axi_evt_in_done_ch1_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_pdma_axi_evt_in_done_ch1_st(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn pdma_axi_evt_in_done_ch2_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_pdma_axi_evt_in_done_ch2_st(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn pdma_axi_evt_in_suc_eof_ch0_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_pdma_axi_evt_in_suc_eof_ch0_st(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn pdma_axi_evt_in_suc_eof_ch1_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_pdma_axi_evt_in_suc_eof_ch1_st(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn pdma_axi_evt_in_suc_eof_ch2_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_pdma_axi_evt_in_suc_eof_ch2_st(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn pdma_axi_evt_in_fifo_empty_ch0_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_pdma_axi_evt_in_fifo_empty_ch0_st(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn pdma_axi_evt_in_fifo_empty_ch1_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_pdma_axi_evt_in_fifo_empty_ch1_st(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn pdma_axi_evt_in_fifo_empty_ch2_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_pdma_axi_evt_in_fifo_empty_ch2_st(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn pdma_axi_evt_in_fifo_full_ch0_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_pdma_axi_evt_in_fifo_full_ch0_st(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn pdma_axi_evt_in_fifo_full_ch1_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_pdma_axi_evt_in_fifo_full_ch1_st(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn pdma_axi_evt_in_fifo_full_ch2_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_pdma_axi_evt_in_fifo_full_ch2_st(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn pdma_axi_evt_out_done_ch0_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_pdma_axi_evt_out_done_ch0_st(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn pdma_axi_evt_out_done_ch1_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_pdma_axi_evt_out_done_ch1_st(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn pdma_axi_evt_out_done_ch2_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_pdma_axi_evt_out_done_ch2_st(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn pdma_axi_evt_out_eof_ch0_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_pdma_axi_evt_out_eof_ch0_st(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn pdma_axi_evt_out_eof_ch1_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_pdma_axi_evt_out_eof_ch1_st(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn pdma_axi_evt_out_eof_ch2_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_pdma_axi_evt_out_eof_ch2_st(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn pdma_axi_evt_out_total_eof_ch0_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_pdma_axi_evt_out_total_eof_ch0_st(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn pdma_axi_evt_out_total_eof_ch1_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_pdma_axi_evt_out_total_eof_ch1_st(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn pdma_axi_evt_out_total_eof_ch2_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_pdma_axi_evt_out_total_eof_ch2_st(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn pdma_axi_evt_out_fifo_empty_ch0_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_pdma_axi_evt_out_fifo_empty_ch0_st(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn pdma_axi_evt_out_fifo_empty_ch1_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_pdma_axi_evt_out_fifo_empty_ch1_st(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn pdma_axi_evt_out_fifo_empty_ch2_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_pdma_axi_evt_out_fifo_empty_ch2_st(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn pdma_axi_evt_out_fifo_full_ch0_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_pdma_axi_evt_out_fifo_full_ch0_st(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn pdma_axi_evt_out_fifo_full_ch1_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_pdma_axi_evt_out_fifo_full_ch1_st(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn pdma_axi_evt_out_fifo_full_ch2_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_pdma_axi_evt_out_fifo_full_ch2_st(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn pmu_evt_sleep_weekup_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_pmu_evt_sleep_weekup_st(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn dma2d_evt_in_done_ch0_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_dma2d_evt_in_done_ch0_st(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn dma2d_evt_in_done_ch1_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_dma2d_evt_in_done_ch1_st(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn dma2d_evt_in_suc_eof_ch0_st(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_dma2d_evt_in_suc_eof_ch0_st(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EvtSt6Clr(pub u32);

impl EvtSt6Clr {
    pub const fn set_pdma_ahb_evt_out_fifo_full_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_pdma_axi_evt_in_done_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_pdma_axi_evt_in_done_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_pdma_axi_evt_in_done_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_pdma_axi_evt_in_suc_eof_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_pdma_axi_evt_in_suc_eof_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_pdma_axi_evt_in_suc_eof_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_pdma_axi_evt_in_fifo_empty_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_pdma_axi_evt_in_fifo_empty_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_pdma_axi_evt_in_fifo_empty_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_pdma_axi_evt_in_fifo_full_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_pdma_axi_evt_in_fifo_full_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_pdma_axi_evt_in_fifo_full_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_pdma_axi_evt_out_done_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_pdma_axi_evt_out_done_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_pdma_axi_evt_out_done_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_pdma_axi_evt_out_eof_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_pdma_axi_evt_out_eof_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_pdma_axi_evt_out_eof_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_pdma_axi_evt_out_total_eof_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_pdma_axi_evt_out_total_eof_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_pdma_axi_evt_out_total_eof_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_pdma_axi_evt_out_fifo_empty_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_pdma_axi_evt_out_fifo_empty_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_pdma_axi_evt_out_fifo_empty_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_pdma_axi_evt_out_fifo_full_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_pdma_axi_evt_out_fifo_full_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_pdma_axi_evt_out_fifo_full_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_pmu_evt_sleep_weekup_st_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_dma2d_evt_in_done_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_dma2d_evt_in_done_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_dma2d_evt_in_suc_eof_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EvtSt7(pub u32);

impl EvtSt7 {
    pub const fn dma2d_evt_in_suc_eof_ch1_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dma2d_evt_in_suc_eof_ch1_st(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn dma2d_evt_out_done_ch0_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_dma2d_evt_out_done_ch0_st(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn dma2d_evt_out_done_ch1_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_dma2d_evt_out_done_ch1_st(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn dma2d_evt_out_done_ch2_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_dma2d_evt_out_done_ch2_st(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn dma2d_evt_out_eof_ch0_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_dma2d_evt_out_eof_ch0_st(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn dma2d_evt_out_eof_ch1_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_dma2d_evt_out_eof_ch1_st(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma2d_evt_out_eof_ch2_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma2d_evt_out_eof_ch2_st(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dma2d_evt_out_total_eof_ch0_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dma2d_evt_out_total_eof_ch0_st(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn dma2d_evt_out_total_eof_ch1_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_dma2d_evt_out_total_eof_ch1_st(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn dma2d_evt_out_total_eof_ch2_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_dma2d_evt_out_total_eof_ch2_st(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EvtSt7Clr(pub u32);

impl EvtSt7Clr {
    pub const fn set_dma2d_evt_in_suc_eof_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_dma2d_evt_out_done_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_dma2d_evt_out_done_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_dma2d_evt_out_done_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_dma2d_evt_out_eof_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_dma2d_evt_out_eof_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_dma2d_evt_out_eof_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_dma2d_evt_out_total_eof_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_dma2d_evt_out_total_eof_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_dma2d_evt_out_total_eof_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TaskSt0(pub u32);

impl TaskSt0 {
    pub const fn gpio_task_ch0_set_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gpio_task_ch0_set_st(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gpio_task_ch1_set_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gpio_task_ch1_set_st(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gpio_task_ch2_set_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gpio_task_ch2_set_st(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gpio_task_ch3_set_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gpio_task_ch3_set_st(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn gpio_task_ch4_set_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpio_task_ch4_set_st(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn gpio_task_ch5_set_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_gpio_task_ch5_set_st(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn gpio_task_ch6_set_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_gpio_task_ch6_set_st(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gpio_task_ch7_set_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gpio_task_ch7_set_st(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn gpio_task_ch0_clear_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gpio_task_ch0_clear_st(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gpio_task_ch1_clear_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gpio_task_ch1_clear_st(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gpio_task_ch2_clear_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gpio_task_ch2_clear_st(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gpio_task_ch3_clear_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gpio_task_ch3_clear_st(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gpio_task_ch4_clear_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gpio_task_ch4_clear_st(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gpio_task_ch5_clear_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gpio_task_ch5_clear_st(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gpio_task_ch6_clear_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gpio_task_ch6_clear_st(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn gpio_task_ch7_clear_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_gpio_task_ch7_clear_st(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn gpio_task_ch0_toggle_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_gpio_task_ch0_toggle_st(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn gpio_task_ch1_toggle_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_gpio_task_ch1_toggle_st(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn gpio_task_ch2_toggle_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_gpio_task_ch2_toggle_st(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn gpio_task_ch3_toggle_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_gpio_task_ch3_toggle_st(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn gpio_task_ch4_toggle_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_gpio_task_ch4_toggle_st(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn gpio_task_ch5_toggle_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_gpio_task_ch5_toggle_st(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gpio_task_ch6_toggle_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gpio_task_ch6_toggle_st(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn gpio_task_ch7_toggle_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_gpio_task_ch7_toggle_st(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn ledc_task_timer0_res_update_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_ledc_task_timer0_res_update_st(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn ledc_task_timer1_res_update_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_ledc_task_timer1_res_update_st(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn ledc_task_timer2_res_update_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_ledc_task_timer2_res_update_st(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn ledc_task_timer3_res_update_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_ledc_task_timer3_res_update_st(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn ledc_task_duty_scale_update_ch0_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_ledc_task_duty_scale_update_ch0_st(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn ledc_task_duty_scale_update_ch1_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_ledc_task_duty_scale_update_ch1_st(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn ledc_task_duty_scale_update_ch2_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_ledc_task_duty_scale_update_ch2_st(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ledc_task_duty_scale_update_ch3_st(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ledc_task_duty_scale_update_ch3_st(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TaskSt0Clr(pub u32);

impl TaskSt0Clr {
    pub const fn set_gpio_task_ch0_set_st_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_gpio_task_ch1_set_st_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_gpio_task_ch2_set_st_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_gpio_task_ch3_set_st_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_gpio_task_ch4_set_st_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_gpio_task_ch5_set_st_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_gpio_task_ch6_set_st_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_gpio_task_ch7_set_st_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_gpio_task_ch0_clear_st_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_gpio_task_ch1_clear_st_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_gpio_task_ch2_clear_st_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_gpio_task_ch3_clear_st_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_gpio_task_ch4_clear_st_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_gpio_task_ch5_clear_st_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_gpio_task_ch6_clear_st_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_gpio_task_ch7_clear_st_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_gpio_task_ch0_toggle_st_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_gpio_task_ch1_toggle_st_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_gpio_task_ch2_toggle_st_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_gpio_task_ch3_toggle_st_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_gpio_task_ch4_toggle_st_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_gpio_task_ch5_toggle_st_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_gpio_task_ch6_toggle_st_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_gpio_task_ch7_toggle_st_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_ledc_task_timer0_res_update_st_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_ledc_task_timer1_res_update_st_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_ledc_task_timer2_res_update_st_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_ledc_task_timer3_res_update_st_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_ledc_task_duty_scale_update_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_ledc_task_duty_scale_update_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_ledc_task_duty_scale_update_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_ledc_task_duty_scale_update_ch3_st_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TaskSt1(pub u32);

impl TaskSt1 {
    pub const fn ledc_task_duty_scale_update_ch4_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ledc_task_duty_scale_update_ch4_st(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ledc_task_duty_scale_update_ch5_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ledc_task_duty_scale_update_ch5_st(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ledc_task_duty_scale_update_ch6_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ledc_task_duty_scale_update_ch6_st(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ledc_task_duty_scale_update_ch7_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ledc_task_duty_scale_update_ch7_st(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ledc_task_timer0_cap_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ledc_task_timer0_cap_st(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ledc_task_timer1_cap_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ledc_task_timer1_cap_st(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ledc_task_timer2_cap_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ledc_task_timer2_cap_st(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ledc_task_timer3_cap_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ledc_task_timer3_cap_st(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ledc_task_sig_out_dis_ch0_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ledc_task_sig_out_dis_ch0_st(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ledc_task_sig_out_dis_ch1_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ledc_task_sig_out_dis_ch1_st(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ledc_task_sig_out_dis_ch2_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ledc_task_sig_out_dis_ch2_st(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ledc_task_sig_out_dis_ch3_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ledc_task_sig_out_dis_ch3_st(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ledc_task_sig_out_dis_ch4_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_ledc_task_sig_out_dis_ch4_st(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn ledc_task_sig_out_dis_ch5_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ledc_task_sig_out_dis_ch5_st(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ledc_task_sig_out_dis_ch6_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ledc_task_sig_out_dis_ch6_st(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ledc_task_sig_out_dis_ch7_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_ledc_task_sig_out_dis_ch7_st(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn ledc_task_ovf_cnt_rst_ch0_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ledc_task_ovf_cnt_rst_ch0_st(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ledc_task_ovf_cnt_rst_ch1_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_ledc_task_ovf_cnt_rst_ch1_st(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn ledc_task_ovf_cnt_rst_ch2_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_ledc_task_ovf_cnt_rst_ch2_st(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn ledc_task_ovf_cnt_rst_ch3_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_ledc_task_ovf_cnt_rst_ch3_st(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn ledc_task_ovf_cnt_rst_ch4_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_ledc_task_ovf_cnt_rst_ch4_st(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn ledc_task_ovf_cnt_rst_ch5_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_ledc_task_ovf_cnt_rst_ch5_st(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn ledc_task_ovf_cnt_rst_ch6_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_ledc_task_ovf_cnt_rst_ch6_st(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn ledc_task_ovf_cnt_rst_ch7_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_ledc_task_ovf_cnt_rst_ch7_st(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn ledc_task_timer0_rst_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_ledc_task_timer0_rst_st(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn ledc_task_timer1_rst_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_ledc_task_timer1_rst_st(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn ledc_task_timer2_rst_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_ledc_task_timer2_rst_st(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn ledc_task_timer3_rst_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_ledc_task_timer3_rst_st(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn ledc_task_timer0_resume_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_ledc_task_timer0_resume_st(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn ledc_task_timer1_resume_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_ledc_task_timer1_resume_st(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn ledc_task_timer2_resume_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_ledc_task_timer2_resume_st(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ledc_task_timer3_resume_st(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ledc_task_timer3_resume_st(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TaskSt1Clr(pub u32);

impl TaskSt1Clr {
    pub const fn set_ledc_task_duty_scale_update_ch4_st_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_ledc_task_duty_scale_update_ch5_st_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_ledc_task_duty_scale_update_ch6_st_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_ledc_task_duty_scale_update_ch7_st_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_ledc_task_timer0_cap_st_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_ledc_task_timer1_cap_st_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_ledc_task_timer2_cap_st_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_ledc_task_timer3_cap_st_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_ledc_task_sig_out_dis_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_ledc_task_sig_out_dis_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_ledc_task_sig_out_dis_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_ledc_task_sig_out_dis_ch3_st_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_ledc_task_sig_out_dis_ch4_st_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_ledc_task_sig_out_dis_ch5_st_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_ledc_task_sig_out_dis_ch6_st_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_ledc_task_sig_out_dis_ch7_st_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_ledc_task_ovf_cnt_rst_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_ledc_task_ovf_cnt_rst_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_ledc_task_ovf_cnt_rst_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_ledc_task_ovf_cnt_rst_ch3_st_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_ledc_task_ovf_cnt_rst_ch4_st_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_ledc_task_ovf_cnt_rst_ch5_st_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_ledc_task_ovf_cnt_rst_ch6_st_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_ledc_task_ovf_cnt_rst_ch7_st_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_ledc_task_timer0_rst_st_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_ledc_task_timer1_rst_st_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_ledc_task_timer2_rst_st_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_ledc_task_timer3_rst_st_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_ledc_task_timer0_resume_st_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_ledc_task_timer1_resume_st_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_ledc_task_timer2_resume_st_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_ledc_task_timer3_resume_st_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TaskSt2(pub u32);

impl TaskSt2 {
    pub const fn ledc_task_timer0_pause_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ledc_task_timer0_pause_st(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ledc_task_timer1_pause_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ledc_task_timer1_pause_st(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ledc_task_timer2_pause_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ledc_task_timer2_pause_st(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ledc_task_timer3_pause_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ledc_task_timer3_pause_st(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ledc_task_gamma_restart_ch0_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ledc_task_gamma_restart_ch0_st(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ledc_task_gamma_restart_ch1_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ledc_task_gamma_restart_ch1_st(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ledc_task_gamma_restart_ch2_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ledc_task_gamma_restart_ch2_st(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ledc_task_gamma_restart_ch3_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ledc_task_gamma_restart_ch3_st(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ledc_task_gamma_restart_ch4_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ledc_task_gamma_restart_ch4_st(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ledc_task_gamma_restart_ch5_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ledc_task_gamma_restart_ch5_st(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ledc_task_gamma_restart_ch6_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ledc_task_gamma_restart_ch6_st(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ledc_task_gamma_restart_ch7_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ledc_task_gamma_restart_ch7_st(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ledc_task_gamma_pause_ch0_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_ledc_task_gamma_pause_ch0_st(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn ledc_task_gamma_pause_ch1_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ledc_task_gamma_pause_ch1_st(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ledc_task_gamma_pause_ch2_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ledc_task_gamma_pause_ch2_st(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ledc_task_gamma_pause_ch3_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_ledc_task_gamma_pause_ch3_st(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn ledc_task_gamma_pause_ch4_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ledc_task_gamma_pause_ch4_st(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ledc_task_gamma_pause_ch5_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_ledc_task_gamma_pause_ch5_st(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn ledc_task_gamma_pause_ch6_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_ledc_task_gamma_pause_ch6_st(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn ledc_task_gamma_pause_ch7_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_ledc_task_gamma_pause_ch7_st(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn ledc_task_gamma_resume_ch0_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_ledc_task_gamma_resume_ch0_st(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn ledc_task_gamma_resume_ch1_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_ledc_task_gamma_resume_ch1_st(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn ledc_task_gamma_resume_ch2_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_ledc_task_gamma_resume_ch2_st(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn ledc_task_gamma_resume_ch3_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_ledc_task_gamma_resume_ch3_st(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn ledc_task_gamma_resume_ch4_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_ledc_task_gamma_resume_ch4_st(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn ledc_task_gamma_resume_ch5_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_ledc_task_gamma_resume_ch5_st(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn ledc_task_gamma_resume_ch6_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_ledc_task_gamma_resume_ch6_st(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn ledc_task_gamma_resume_ch7_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_ledc_task_gamma_resume_ch7_st(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn tg0_task_cnt_start_timer0_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_tg0_task_cnt_start_timer0_st(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn tg0_task_alarm_start_timer0_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_tg0_task_alarm_start_timer0_st(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn tg0_task_cnt_stop_timer0_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_tg0_task_cnt_stop_timer0_st(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn tg0_task_cnt_reload_timer0_st(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_tg0_task_cnt_reload_timer0_st(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TaskSt2Clr(pub u32);

impl TaskSt2Clr {
    pub const fn set_ledc_task_timer0_pause_st_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_ledc_task_timer1_pause_st_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_ledc_task_timer2_pause_st_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_ledc_task_timer3_pause_st_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_ledc_task_gamma_restart_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_ledc_task_gamma_restart_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_ledc_task_gamma_restart_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_ledc_task_gamma_restart_ch3_st_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_ledc_task_gamma_restart_ch4_st_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_ledc_task_gamma_restart_ch5_st_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_ledc_task_gamma_restart_ch6_st_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_ledc_task_gamma_restart_ch7_st_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_ledc_task_gamma_pause_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_ledc_task_gamma_pause_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_ledc_task_gamma_pause_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_ledc_task_gamma_pause_ch3_st_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_ledc_task_gamma_pause_ch4_st_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_ledc_task_gamma_pause_ch5_st_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_ledc_task_gamma_pause_ch6_st_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_ledc_task_gamma_pause_ch7_st_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_ledc_task_gamma_resume_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_ledc_task_gamma_resume_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_ledc_task_gamma_resume_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_ledc_task_gamma_resume_ch3_st_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_ledc_task_gamma_resume_ch4_st_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_ledc_task_gamma_resume_ch5_st_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_ledc_task_gamma_resume_ch6_st_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_ledc_task_gamma_resume_ch7_st_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_tg0_task_cnt_start_timer0_st_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_tg0_task_alarm_start_timer0_st_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_tg0_task_cnt_stop_timer0_st_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_tg0_task_cnt_reload_timer0_st_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TaskSt3(pub u32);

impl TaskSt3 {
    pub const fn tg0_task_cnt_cap_timer0_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tg0_task_cnt_cap_timer0_st(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tg0_task_cnt_start_timer1_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tg0_task_cnt_start_timer1_st(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn tg0_task_alarm_start_timer1_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_tg0_task_alarm_start_timer1_st(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn tg0_task_cnt_stop_timer1_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tg0_task_cnt_stop_timer1_st(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn tg0_task_cnt_reload_timer1_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_tg0_task_cnt_reload_timer1_st(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn tg0_task_cnt_cap_timer1_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_tg0_task_cnt_cap_timer1_st(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn tg1_task_cnt_start_timer0_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_tg1_task_cnt_start_timer0_st(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn tg1_task_alarm_start_timer0_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_tg1_task_alarm_start_timer0_st(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn tg1_task_cnt_stop_timer0_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_tg1_task_cnt_stop_timer0_st(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn tg1_task_cnt_reload_timer0_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_tg1_task_cnt_reload_timer0_st(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn tg1_task_cnt_cap_timer0_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_tg1_task_cnt_cap_timer0_st(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn tg1_task_cnt_start_timer1_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_tg1_task_cnt_start_timer1_st(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn tg1_task_alarm_start_timer1_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_tg1_task_alarm_start_timer1_st(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn tg1_task_cnt_stop_timer1_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_tg1_task_cnt_stop_timer1_st(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn tg1_task_cnt_reload_timer1_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_tg1_task_cnt_reload_timer1_st(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn tg1_task_cnt_cap_timer1_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_tg1_task_cnt_cap_timer1_st(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn mcpwm0_task_cmpr0_a_up_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_mcpwm0_task_cmpr0_a_up_st(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn mcpwm0_task_cmpr1_a_up_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_mcpwm0_task_cmpr1_a_up_st(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn mcpwm0_task_cmpr2_a_up_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_mcpwm0_task_cmpr2_a_up_st(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn mcpwm0_task_cmpr0_b_up_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_mcpwm0_task_cmpr0_b_up_st(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn mcpwm0_task_cmpr1_b_up_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_mcpwm0_task_cmpr1_b_up_st(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn mcpwm0_task_cmpr2_b_up_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_mcpwm0_task_cmpr2_b_up_st(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn mcpwm0_task_gen_stop_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_mcpwm0_task_gen_stop_st(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn mcpwm0_task_timer0_syn_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_mcpwm0_task_timer0_syn_st(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn mcpwm0_task_timer1_syn_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_mcpwm0_task_timer1_syn_st(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn mcpwm0_task_timer2_syn_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_mcpwm0_task_timer2_syn_st(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn mcpwm0_task_timer0_period_up_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_mcpwm0_task_timer0_period_up_st(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn mcpwm0_task_timer1_period_up_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_mcpwm0_task_timer1_period_up_st(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn mcpwm0_task_timer2_period_up_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_mcpwm0_task_timer2_period_up_st(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn mcpwm0_task_tz0_ost_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_mcpwm0_task_tz0_ost_st(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn mcpwm0_task_tz1_ost_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_mcpwm0_task_tz1_ost_st(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn mcpwm0_task_tz2_ost_st(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_mcpwm0_task_tz2_ost_st(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TaskSt3Clr(pub u32);

impl TaskSt3Clr {
    pub const fn set_tg0_task_cnt_cap_timer0_st_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_tg0_task_cnt_start_timer1_st_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_tg0_task_alarm_start_timer1_st_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_tg0_task_cnt_stop_timer1_st_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_tg0_task_cnt_reload_timer1_st_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_tg0_task_cnt_cap_timer1_st_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_tg1_task_cnt_start_timer0_st_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_tg1_task_alarm_start_timer0_st_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_tg1_task_cnt_stop_timer0_st_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_tg1_task_cnt_reload_timer0_st_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_tg1_task_cnt_cap_timer0_st_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_tg1_task_cnt_start_timer1_st_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_tg1_task_alarm_start_timer1_st_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_tg1_task_cnt_stop_timer1_st_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_tg1_task_cnt_reload_timer1_st_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_tg1_task_cnt_cap_timer1_st_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_mcpwm0_task_cmpr0_a_up_st_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_mcpwm0_task_cmpr1_a_up_st_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_mcpwm0_task_cmpr2_a_up_st_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_mcpwm0_task_cmpr0_b_up_st_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_mcpwm0_task_cmpr1_b_up_st_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_mcpwm0_task_cmpr2_b_up_st_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_mcpwm0_task_gen_stop_st_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_mcpwm0_task_timer0_syn_st_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_mcpwm0_task_timer1_syn_st_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_mcpwm0_task_timer2_syn_st_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_mcpwm0_task_timer0_period_up_st_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_mcpwm0_task_timer1_period_up_st_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_mcpwm0_task_timer2_period_up_st_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_mcpwm0_task_tz0_ost_st_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_mcpwm0_task_tz1_ost_st_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_mcpwm0_task_tz2_ost_st_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TaskSt4(pub u32);

impl TaskSt4 {
    pub const fn mcpwm0_task_clr0_ost_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mcpwm0_task_clr0_ost_st(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mcpwm0_task_clr1_ost_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mcpwm0_task_clr1_ost_st(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mcpwm0_task_clr2_ost_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mcpwm0_task_clr2_ost_st(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn mcpwm0_task_cap0_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_mcpwm0_task_cap0_st(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mcpwm0_task_cap1_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_mcpwm0_task_cap1_st(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn mcpwm0_task_cap2_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_mcpwm0_task_cap2_st(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn mcpwm1_task_cmpr0_a_up_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_mcpwm1_task_cmpr0_a_up_st(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn mcpwm1_task_cmpr1_a_up_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_mcpwm1_task_cmpr1_a_up_st(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn mcpwm1_task_cmpr2_a_up_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_mcpwm1_task_cmpr2_a_up_st(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn mcpwm1_task_cmpr0_b_up_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_mcpwm1_task_cmpr0_b_up_st(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn mcpwm1_task_cmpr1_b_up_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_mcpwm1_task_cmpr1_b_up_st(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn mcpwm1_task_cmpr2_b_up_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_mcpwm1_task_cmpr2_b_up_st(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn mcpwm1_task_gen_stop_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_mcpwm1_task_gen_stop_st(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn mcpwm1_task_timer0_syn_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_mcpwm1_task_timer0_syn_st(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn mcpwm1_task_timer1_syn_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_mcpwm1_task_timer1_syn_st(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn mcpwm1_task_timer2_syn_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_mcpwm1_task_timer2_syn_st(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn mcpwm1_task_timer0_period_up_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_mcpwm1_task_timer0_period_up_st(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn mcpwm1_task_timer1_period_up_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_mcpwm1_task_timer1_period_up_st(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn mcpwm1_task_timer2_period_up_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_mcpwm1_task_timer2_period_up_st(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn mcpwm1_task_tz0_ost_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_mcpwm1_task_tz0_ost_st(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn mcpwm1_task_tz1_ost_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_mcpwm1_task_tz1_ost_st(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn mcpwm1_task_tz2_ost_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_mcpwm1_task_tz2_ost_st(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn mcpwm1_task_clr0_ost_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_mcpwm1_task_clr0_ost_st(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn mcpwm1_task_clr1_ost_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_mcpwm1_task_clr1_ost_st(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn mcpwm1_task_clr2_ost_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_mcpwm1_task_clr2_ost_st(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn mcpwm1_task_cap0_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_mcpwm1_task_cap0_st(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn mcpwm1_task_cap1_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_mcpwm1_task_cap1_st(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn mcpwm1_task_cap2_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_mcpwm1_task_cap2_st(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn adc_task_sample0_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_adc_task_sample0_st(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn adc_task_sample1_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_adc_task_sample1_st(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn adc_task_start0_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_adc_task_start0_st(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn adc_task_stop0_st(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_adc_task_stop0_st(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TaskSt4Clr(pub u32);

impl TaskSt4Clr {
    pub const fn set_mcpwm0_task_clr0_ost_st_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_mcpwm0_task_clr1_ost_st_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_mcpwm0_task_clr2_ost_st_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_mcpwm0_task_cap0_st_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_mcpwm0_task_cap1_st_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_mcpwm0_task_cap2_st_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_mcpwm1_task_cmpr0_a_up_st_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_mcpwm1_task_cmpr1_a_up_st_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_mcpwm1_task_cmpr2_a_up_st_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_mcpwm1_task_cmpr0_b_up_st_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_mcpwm1_task_cmpr1_b_up_st_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_mcpwm1_task_cmpr2_b_up_st_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_mcpwm1_task_gen_stop_st_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_mcpwm1_task_timer0_syn_st_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_mcpwm1_task_timer1_syn_st_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_mcpwm1_task_timer2_syn_st_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_mcpwm1_task_timer0_period_up_st_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_mcpwm1_task_timer1_period_up_st_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_mcpwm1_task_timer2_period_up_st_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_mcpwm1_task_tz0_ost_st_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_mcpwm1_task_tz1_ost_st_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_mcpwm1_task_tz2_ost_st_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_mcpwm1_task_clr0_ost_st_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_mcpwm1_task_clr1_ost_st_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_mcpwm1_task_clr2_ost_st_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_mcpwm1_task_cap0_st_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_mcpwm1_task_cap1_st_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_mcpwm1_task_cap2_st_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_adc_task_sample0_st_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_adc_task_sample1_st_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_adc_task_start0_st_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_adc_task_stop0_st_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TaskSt5(pub u32);

impl TaskSt5 {
    pub const fn regdma_task_start0_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_regdma_task_start0_st(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn regdma_task_start1_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_regdma_task_start1_st(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn regdma_task_start2_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_regdma_task_start2_st(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn regdma_task_start3_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_regdma_task_start3_st(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn tmpsnsr_task_start_sample_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_tmpsnsr_task_start_sample_st(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn tmpsnsr_task_stop_sample_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_tmpsnsr_task_stop_sample_st(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn i2s0_task_start_rx_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_i2s0_task_start_rx_st(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn i2s0_task_start_tx_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_i2s0_task_start_tx_st(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn i2s0_task_stop_rx_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_i2s0_task_stop_rx_st(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn i2s0_task_stop_tx_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_i2s0_task_stop_tx_st(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn i2s1_task_start_rx_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_i2s1_task_start_rx_st(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn i2s1_task_start_tx_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_i2s1_task_start_tx_st(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn i2s1_task_stop_rx_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_i2s1_task_stop_rx_st(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn i2s1_task_stop_tx_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_i2s1_task_stop_tx_st(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn i2s2_task_start_rx_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_i2s2_task_start_rx_st(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn i2s2_task_start_tx_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_i2s2_task_start_tx_st(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn i2s2_task_stop_rx_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_i2s2_task_stop_rx_st(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn i2s2_task_stop_tx_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_i2s2_task_stop_tx_st(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn ulp_task_wakeup_cpu_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_ulp_task_wakeup_cpu_st(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn ulp_task_int_cpu_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_ulp_task_int_cpu_st(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn rtc_task_start_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_rtc_task_start_st(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn rtc_task_stop_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_rtc_task_stop_st(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn rtc_task_clr_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_rtc_task_clr_st(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn rtc_task_triggerflw_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_rtc_task_triggerflw_st(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn pdma_ahb_task_in_start_ch0_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_pdma_ahb_task_in_start_ch0_st(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn pdma_ahb_task_in_start_ch1_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_pdma_ahb_task_in_start_ch1_st(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn pdma_ahb_task_in_start_ch2_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_pdma_ahb_task_in_start_ch2_st(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn pdma_ahb_task_out_start_ch0_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_pdma_ahb_task_out_start_ch0_st(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn pdma_ahb_task_out_start_ch1_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_pdma_ahb_task_out_start_ch1_st(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn pdma_ahb_task_out_start_ch2_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_pdma_ahb_task_out_start_ch2_st(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn pdma_axi_task_in_start_ch0_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_pdma_axi_task_in_start_ch0_st(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn pdma_axi_task_in_start_ch1_st(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_pdma_axi_task_in_start_ch1_st(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TaskSt5Clr(pub u32);

impl TaskSt5Clr {
    pub const fn set_regdma_task_start0_st_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_regdma_task_start1_st_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_regdma_task_start2_st_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_regdma_task_start3_st_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_tmpsnsr_task_start_sample_st_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_tmpsnsr_task_stop_sample_st_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_i2s0_task_start_rx_st_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_i2s0_task_start_tx_st_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_i2s0_task_stop_rx_st_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_i2s0_task_stop_tx_st_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_i2s1_task_start_rx_st_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_i2s1_task_start_tx_st_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_i2s1_task_stop_rx_st_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_i2s1_task_stop_tx_st_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_i2s2_task_start_rx_st_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_i2s2_task_start_tx_st_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_i2s2_task_stop_rx_st_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_i2s2_task_stop_tx_st_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_ulp_task_wakeup_cpu_st_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_ulp_task_int_cpu_st_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_rtc_task_start_st_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_rtc_task_stop_st_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_rtc_task_clr_st_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_rtc_task_triggerflw_st_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_pdma_ahb_task_in_start_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_pdma_ahb_task_in_start_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_pdma_ahb_task_in_start_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_pdma_ahb_task_out_start_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_pdma_ahb_task_out_start_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_pdma_ahb_task_out_start_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_pdma_axi_task_in_start_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_pdma_axi_task_in_start_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TaskSt6(pub u32);

impl TaskSt6 {
    pub const fn pdma_axi_task_in_start_ch2_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_pdma_axi_task_in_start_ch2_st(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn pdma_axi_task_out_start_ch0_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_pdma_axi_task_out_start_ch0_st(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn pdma_axi_task_out_start_ch1_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_pdma_axi_task_out_start_ch1_st(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn pdma_axi_task_out_start_ch2_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_pdma_axi_task_out_start_ch2_st(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn pmu_task_sleep_req_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_pmu_task_sleep_req_st(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn dma2d_task_in_start_ch0_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_dma2d_task_in_start_ch0_st(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dma2d_task_in_start_ch1_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dma2d_task_in_start_ch1_st(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dma2d_task_in_dscr_ready_ch0_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dma2d_task_in_dscr_ready_ch0_st(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn dma2d_task_in_dscr_ready_ch1_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_dma2d_task_in_dscr_ready_ch1_st(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn dma2d_task_out_start_ch0_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_dma2d_task_out_start_ch0_st(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn dma2d_task_out_start_ch1_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_dma2d_task_out_start_ch1_st(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn dma2d_task_out_start_ch2_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_dma2d_task_out_start_ch2_st(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn dma2d_task_out_dscr_ready_ch0_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_dma2d_task_out_dscr_ready_ch0_st(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn dma2d_task_out_dscr_ready_ch1_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_dma2d_task_out_dscr_ready_ch1_st(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn dma2d_task_out_dscr_ready_ch2_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_dma2d_task_out_dscr_ready_ch2_st(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TaskSt6Clr(pub u32);

impl TaskSt6Clr {
    pub const fn set_pdma_axi_task_in_start_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_pdma_axi_task_out_start_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_pdma_axi_task_out_start_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_pdma_axi_task_out_start_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_pmu_task_sleep_req_st_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_dma2d_task_in_start_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_dma2d_task_in_start_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_dma2d_task_in_dscr_ready_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_dma2d_task_in_dscr_ready_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_dma2d_task_out_start_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_dma2d_task_out_start_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_dma2d_task_out_start_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_dma2d_task_out_dscr_ready_ch0_st_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_dma2d_task_out_dscr_ready_ch1_st_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_dma2d_task_out_dscr_ready_ch2_st_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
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

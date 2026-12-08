/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/pvt_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Pvt {
    address: usize,
}

impl Pvt {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn pmup_bitmap_high(self, n: usize) -> Reg<PmupBitmapHigh, RW> { assert!(n < 5); unsafe { Reg::new(self.address + 0x0 + n * 0x4) } }
    pub const fn pmup_bitmap_low(self, n: usize) -> Reg<PmupBitmapLow, RW> { assert!(n < 5); unsafe { Reg::new(self.address + 0x14 + n * 0x4) } }
    pub const fn pmup_drv_cfg(self) -> Reg<PmupDrvCfg, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn pmup_channel_cfg(self) -> Reg<PmupChannelCfg, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn clk_cfg(self) -> Reg<ClkCfg, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn dbias_channel_sel0(self) -> Reg<DbiasChannelSel0, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn dbias_channel_sel1(self) -> Reg<DbiasChannelSel1, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn dbias_channel_sel(self, n: usize) -> Reg<DbiasChannelSel, RW> { assert!(n < 5); unsafe { Reg::new(self.address + 0x3c + n * 0x4) } }
    pub const fn dbias_cmd(self, n: usize) -> Reg<DbiasCmd, RW> { assert!(n < 5); unsafe { Reg::new(self.address + 0x50 + n * 0x4) } }
    pub const fn dbias_timer(self) -> Reg<DbiasTimer, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn comb_pd_site0_unit_vt0_conf1(self, n: usize) -> Reg<CombPdSite0UnitVt0Conf1, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x68 + n * 0x4) } }
    pub const fn comb_pd_site0_unit_vt1_conf1(self, n: usize) -> Reg<CombPdSite0UnitVt1Conf1, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x78 + n * 0x4) } }
    pub const fn comb_pd_site0_unit_vt2_conf1(self, n: usize) -> Reg<CombPdSite0UnitVt2Conf1, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x88 + n * 0x4) } }
    pub const fn comb_pd_site1_unit_vt0_conf1(self, n: usize) -> Reg<CombPdSite1UnitVt0Conf1, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x98 + n * 0x4) } }
    pub const fn comb_pd_site1_unit_vt1_conf1(self, n: usize) -> Reg<CombPdSite1UnitVt1Conf1, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0xa8 + n * 0x4) } }
    pub const fn comb_pd_site1_unit_vt2_conf1(self, n: usize) -> Reg<CombPdSite1UnitVt2Conf1, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0xb8 + n * 0x4) } }
    pub const fn comb_pd_site2_unit_vt0_conf1(self, n: usize) -> Reg<CombPdSite2UnitVt0Conf1, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0xc8 + n * 0x4) } }
    pub const fn comb_pd_site2_unit_vt1_conf1(self, n: usize) -> Reg<CombPdSite2UnitVt1Conf1, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0xd8 + n * 0x4) } }
    pub const fn comb_pd_site2_unit_vt2_conf1(self, n: usize) -> Reg<CombPdSite2UnitVt2Conf1, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0xe8 + n * 0x4) } }
    pub const fn comb_pd_site3_unit_vt0_conf1(self, n: usize) -> Reg<CombPdSite3UnitVt0Conf1, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0xf8 + n * 0x4) } }
    pub const fn comb_pd_site3_unit_vt1_conf1(self, n: usize) -> Reg<CombPdSite3UnitVt1Conf1, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x108 + n * 0x4) } }
    pub const fn comb_pd_site3_unit_vt2_conf1(self, n: usize) -> Reg<CombPdSite3UnitVt2Conf1, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x118 + n * 0x4) } }
    pub const fn comb_pd_site0_unit_vt0_conf2(self, n: usize) -> Reg<CombPdSite0UnitVt0Conf2, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x128 + n * 0x4) } }
    pub const fn comb_pd_site0_unit_vt1_conf2(self, n: usize) -> Reg<CombPdSite0UnitVt1Conf2, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x138 + n * 0x4) } }
    pub const fn comb_pd_site0_unit_vt2_conf2(self, n: usize) -> Reg<CombPdSite0UnitVt2Conf2, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x148 + n * 0x4) } }
    pub const fn comb_pd_site1_unit_vt0_conf2(self, n: usize) -> Reg<CombPdSite1UnitVt0Conf2, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x158 + n * 0x4) } }
    pub const fn comb_pd_site1_unit_vt1_conf2(self, n: usize) -> Reg<CombPdSite1UnitVt1Conf2, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x168 + n * 0x4) } }
    pub const fn comb_pd_site1_unit_vt2_conf2(self, n: usize) -> Reg<CombPdSite1UnitVt2Conf2, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x178 + n * 0x4) } }
    pub const fn comb_pd_site2_unit_vt0_conf2(self, n: usize) -> Reg<CombPdSite2UnitVt0Conf2, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x188 + n * 0x4) } }
    pub const fn comb_pd_site2_unit_vt1_conf2(self, n: usize) -> Reg<CombPdSite2UnitVt1Conf2, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x198 + n * 0x4) } }
    pub const fn comb_pd_site2_unit_vt2_conf2(self, n: usize) -> Reg<CombPdSite2UnitVt2Conf2, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x1a8 + n * 0x4) } }
    pub const fn comb_pd_site3_unit_vt0_conf2(self, n: usize) -> Reg<CombPdSite3UnitVt0Conf2, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x1b8 + n * 0x4) } }
    pub const fn comb_pd_site3_unit_vt1_conf2(self, n: usize) -> Reg<CombPdSite3UnitVt1Conf2, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x1c8 + n * 0x4) } }
    pub const fn comb_pd_site3_unit_vt2_conf2(self, n: usize) -> Reg<CombPdSite3UnitVt2Conf2, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x1d8 + n * 0x4) } }
    pub const fn value_update(self) -> Reg<ValueUpdate, RW> { unsafe { Reg::new(self.address + 0x1e8) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0xffc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PmupBitmapHigh(pub u32);

impl PmupBitmapHigh {
    pub const fn pump_bitmap_high(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_pump_bitmap_high(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PmupBitmapLow(pub u32);

impl PmupBitmapLow {
    pub const fn pump_bitmap_low(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_pump_bitmap_low(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PmupDrvCfg(pub u32);

impl PmupDrvCfg {
    pub const fn pump_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_pump_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn clk_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn pump_drv4(self) -> u32 { get(self.0, 11, 4) }
    pub const fn set_pump_drv4(&mut self, value: u32) { set(&mut self.0, 11, 4, value) }
    pub const fn pump_drv3(self) -> u32 { get(self.0, 15, 4) }
    pub const fn set_pump_drv3(&mut self, value: u32) { set(&mut self.0, 15, 4, value) }
    pub const fn pump_drv2(self) -> u32 { get(self.0, 19, 4) }
    pub const fn set_pump_drv2(&mut self, value: u32) { set(&mut self.0, 19, 4, value) }
    pub const fn pump_drv1(self) -> u32 { get(self.0, 23, 4) }
    pub const fn set_pump_drv1(&mut self, value: u32) { set(&mut self.0, 23, 4, value) }
    pub const fn pump_drv0(self) -> u32 { get(self.0, 27, 4) }
    pub const fn set_pump_drv0(&mut self, value: u32) { set(&mut self.0, 27, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PmupChannelCfg(pub u32);

impl PmupChannelCfg {
    pub const fn pump_channel_code4(self) -> u32 { get(self.0, 7, 5) }
    pub const fn set_pump_channel_code4(&mut self, value: u32) { set(&mut self.0, 7, 5, value) }
    pub const fn pump_channel_code3(self) -> u32 { get(self.0, 12, 5) }
    pub const fn set_pump_channel_code3(&mut self, value: u32) { set(&mut self.0, 12, 5, value) }
    pub const fn pump_channel_code2(self) -> u32 { get(self.0, 17, 5) }
    pub const fn set_pump_channel_code2(&mut self, value: u32) { set(&mut self.0, 17, 5, value) }
    pub const fn pump_channel_code1(self) -> u32 { get(self.0, 22, 5) }
    pub const fn set_pump_channel_code1(&mut self, value: u32) { set(&mut self.0, 22, 5, value) }
    pub const fn pump_channel_code0(self) -> u32 { get(self.0, 27, 5) }
    pub const fn set_pump_channel_code0(&mut self, value: u32) { set(&mut self.0, 27, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkCfg(pub u32);

impl ClkCfg {
    pub const fn pump_clk_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_pump_clk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn monitor_clk_pvt_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_monitor_clk_pvt_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn clk_sel(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_sel(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DbiasChannelSel0(pub u32);

impl DbiasChannelSel0 {
    pub const fn dbias_channel3_sel(self) -> u32 { get(self.0, 4, 7) }
    pub const fn set_dbias_channel3_sel(&mut self, value: u32) { set(&mut self.0, 4, 7, value) }
    pub const fn dbias_channel2_sel(self) -> u32 { get(self.0, 11, 7) }
    pub const fn set_dbias_channel2_sel(&mut self, value: u32) { set(&mut self.0, 11, 7, value) }
    pub const fn dbias_channel1_sel(self) -> u32 { get(self.0, 18, 7) }
    pub const fn set_dbias_channel1_sel(&mut self, value: u32) { set(&mut self.0, 18, 7, value) }
    pub const fn dbias_channel0_sel(self) -> u32 { get(self.0, 25, 7) }
    pub const fn set_dbias_channel0_sel(&mut self, value: u32) { set(&mut self.0, 25, 7, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DbiasChannelSel1(pub u32);

impl DbiasChannelSel1 {
    pub const fn dbias_channel4_sel(self) -> u32 { get(self.0, 25, 7) }
    pub const fn set_dbias_channel4_sel(&mut self, value: u32) { set(&mut self.0, 25, 7, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DbiasChannelSel(pub u32);

impl DbiasChannelSel {
    pub const fn dbias_channel_cfg(self) -> u32 { get(self.0, 0, 17) }
    pub const fn set_dbias_channel_cfg(&mut self, value: u32) { set(&mut self.0, 0, 17, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DbiasCmd(pub u32);

impl DbiasCmd {
    pub const fn dbias_cmd(self) -> u32 { get(self.0, 0, 17) }
    pub const fn set_dbias_cmd(&mut self, value: u32) { set(&mut self.0, 0, 17, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DbiasTimer(pub u32);

impl DbiasTimer {
    pub const fn timer_target(self) -> u32 { get(self.0, 15, 16) }
    pub const fn set_timer_target(&mut self, value: u32) { set(&mut self.0, 15, 16, value) }
    pub const fn timer_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_timer_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite0UnitVt0Conf1(pub u32);

impl CombPdSite0UnitVt0Conf1 {
    pub const fn monitor_en_vt0_pd_site0_unit(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_monitor_en_vt0_pd_site0_unit(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_timing_err_cnt_clr_vt0_pd_site0_unit(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn delay_limit_vt0_pd_site0_unit(self) -> u32 { get(self.0, 2, 8) }
    pub const fn set_delay_limit_vt0_pd_site0_unit(&mut self, value: u32) { set(&mut self.0, 2, 8, value) }
    pub const fn delay_num_o_vt0_pd_site0_unit(self) -> u32 { get(self.0, 23, 8) }
    pub const fn timing_err_vt0_pd_site0_unit(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite0UnitVt1Conf1(pub u32);

impl CombPdSite0UnitVt1Conf1 {
    pub const fn monitor_en_vt1_pd_site0_unit(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_monitor_en_vt1_pd_site0_unit(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_timing_err_cnt_clr_vt1_pd_site0_unit(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn delay_limit_vt1_pd_site0_unit(self) -> u32 { get(self.0, 2, 8) }
    pub const fn set_delay_limit_vt1_pd_site0_unit(&mut self, value: u32) { set(&mut self.0, 2, 8, value) }
    pub const fn delay_num_o_vt1_pd_site0_unit(self) -> u32 { get(self.0, 23, 8) }
    pub const fn timing_err_vt1_pd_site0_unit(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite0UnitVt2Conf1(pub u32);

impl CombPdSite0UnitVt2Conf1 {
    pub const fn monitor_en_vt2_pd_site0_unit(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_monitor_en_vt2_pd_site0_unit(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_timing_err_cnt_clr_vt2_pd_site0_unit(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn delay_limit_vt2_pd_site0_unit(self) -> u32 { get(self.0, 2, 8) }
    pub const fn set_delay_limit_vt2_pd_site0_unit(&mut self, value: u32) { set(&mut self.0, 2, 8, value) }
    pub const fn delay_num_o_vt2_pd_site0_unit(self) -> u32 { get(self.0, 23, 8) }
    pub const fn timing_err_vt2_pd_site0_unit(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite1UnitVt0Conf1(pub u32);

impl CombPdSite1UnitVt0Conf1 {
    pub const fn monitor_en_vt0_pd_site1_unit(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_monitor_en_vt0_pd_site1_unit(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_timing_err_cnt_clr_vt0_pd_site1_unit(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn delay_limit_vt0_pd_site1_unit(self) -> u32 { get(self.0, 2, 8) }
    pub const fn set_delay_limit_vt0_pd_site1_unit(&mut self, value: u32) { set(&mut self.0, 2, 8, value) }
    pub const fn delay_num_o_vt0_pd_site1_unit(self) -> u32 { get(self.0, 23, 8) }
    pub const fn timing_err_vt0_pd_site1_unit(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite1UnitVt1Conf1(pub u32);

impl CombPdSite1UnitVt1Conf1 {
    pub const fn monitor_en_vt1_pd_site1_unit(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_monitor_en_vt1_pd_site1_unit(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_timing_err_cnt_clr_vt1_pd_site1_unit(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn delay_limit_vt1_pd_site1_unit(self) -> u32 { get(self.0, 2, 8) }
    pub const fn set_delay_limit_vt1_pd_site1_unit(&mut self, value: u32) { set(&mut self.0, 2, 8, value) }
    pub const fn delay_num_o_vt1_pd_site1_unit(self) -> u32 { get(self.0, 23, 8) }
    pub const fn timing_err_vt1_pd_site1_unit(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite1UnitVt2Conf1(pub u32);

impl CombPdSite1UnitVt2Conf1 {
    pub const fn monitor_en_vt2_pd_site1_unit(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_monitor_en_vt2_pd_site1_unit(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_timing_err_cnt_clr_vt2_pd_site1_unit(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn delay_limit_vt2_pd_site1_unit(self) -> u32 { get(self.0, 2, 8) }
    pub const fn set_delay_limit_vt2_pd_site1_unit(&mut self, value: u32) { set(&mut self.0, 2, 8, value) }
    pub const fn delay_num_o_vt2_pd_site1_unit(self) -> u32 { get(self.0, 23, 8) }
    pub const fn timing_err_vt2_pd_site1_unit(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite2UnitVt0Conf1(pub u32);

impl CombPdSite2UnitVt0Conf1 {
    pub const fn monitor_en_vt0_pd_site2_unit(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_monitor_en_vt0_pd_site2_unit(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_timing_err_cnt_clr_vt0_pd_site2_unit(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn delay_limit_vt0_pd_site2_unit(self) -> u32 { get(self.0, 2, 8) }
    pub const fn set_delay_limit_vt0_pd_site2_unit(&mut self, value: u32) { set(&mut self.0, 2, 8, value) }
    pub const fn delay_num_o_vt0_pd_site2_unit(self) -> u32 { get(self.0, 23, 8) }
    pub const fn timing_err_vt0_pd_site2_unit(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite2UnitVt1Conf1(pub u32);

impl CombPdSite2UnitVt1Conf1 {
    pub const fn monitor_en_vt1_pd_site2_unit(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_monitor_en_vt1_pd_site2_unit(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_timing_err_cnt_clr_vt1_pd_site2_unit(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn delay_limit_vt1_pd_site2_unit(self) -> u32 { get(self.0, 2, 8) }
    pub const fn set_delay_limit_vt1_pd_site2_unit(&mut self, value: u32) { set(&mut self.0, 2, 8, value) }
    pub const fn delay_num_o_vt1_pd_site2_unit(self) -> u32 { get(self.0, 23, 8) }
    pub const fn timing_err_vt1_pd_site2_unit(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite2UnitVt2Conf1(pub u32);

impl CombPdSite2UnitVt2Conf1 {
    pub const fn monitor_en_vt2_pd_site2_unit(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_monitor_en_vt2_pd_site2_unit(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_timing_err_cnt_clr_vt2_pd_site2_unit(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn delay_limit_vt2_pd_site2_unit(self) -> u32 { get(self.0, 2, 8) }
    pub const fn set_delay_limit_vt2_pd_site2_unit(&mut self, value: u32) { set(&mut self.0, 2, 8, value) }
    pub const fn delay_num_o_vt2_pd_site2_unit(self) -> u32 { get(self.0, 23, 8) }
    pub const fn timing_err_vt2_pd_site2_unit(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite3UnitVt0Conf1(pub u32);

impl CombPdSite3UnitVt0Conf1 {
    pub const fn monitor_en_vt0_pd_site3_unit(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_monitor_en_vt0_pd_site3_unit(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_timing_err_cnt_clr_vt0_pd_site3_unit(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn delay_limit_vt0_pd_site3_unit(self) -> u32 { get(self.0, 2, 8) }
    pub const fn set_delay_limit_vt0_pd_site3_unit(&mut self, value: u32) { set(&mut self.0, 2, 8, value) }
    pub const fn delay_num_o_vt0_pd_site3_unit(self) -> u32 { get(self.0, 23, 8) }
    pub const fn timing_err_vt0_pd_site3_unit(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite3UnitVt1Conf1(pub u32);

impl CombPdSite3UnitVt1Conf1 {
    pub const fn monitor_en_vt1_pd_site3_unit(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_monitor_en_vt1_pd_site3_unit(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_timing_err_cnt_clr_vt1_pd_site3_unit(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn delay_limit_vt1_pd_site3_unit(self) -> u32 { get(self.0, 2, 8) }
    pub const fn set_delay_limit_vt1_pd_site3_unit(&mut self, value: u32) { set(&mut self.0, 2, 8, value) }
    pub const fn delay_num_o_vt1_pd_site3_unit(self) -> u32 { get(self.0, 23, 8) }
    pub const fn timing_err_vt1_pd_site3_unit(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite3UnitVt2Conf1(pub u32);

impl CombPdSite3UnitVt2Conf1 {
    pub const fn monitor_en_vt2_pd_site3_unit(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_monitor_en_vt2_pd_site3_unit(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_timing_err_cnt_clr_vt2_pd_site3_unit(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn delay_limit_vt2_pd_site3_unit(self) -> u32 { get(self.0, 2, 8) }
    pub const fn set_delay_limit_vt2_pd_site3_unit(&mut self, value: u32) { set(&mut self.0, 2, 8, value) }
    pub const fn delay_num_o_vt2_pd_site3_unit(self) -> u32 { get(self.0, 23, 8) }
    pub const fn timing_err_vt2_pd_site3_unit(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite0UnitVt0Conf2(pub u32);

impl CombPdSite0UnitVt0Conf2 {
    pub const fn monitor_edg_mod_vt0_pd_site0_unit(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_monitor_edg_mod_vt0_pd_site0_unit(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn delay_ovf_vt0_pd_site0_unit(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn timing_err_cnt_o_vt0_pd_site0_unit(self) -> u32 { get(self.0, 16, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite0UnitVt1Conf2(pub u32);

impl CombPdSite0UnitVt1Conf2 {
    pub const fn monitor_edg_mod_vt1_pd_site0_unit(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_monitor_edg_mod_vt1_pd_site0_unit(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn delay_ovf_vt1_pd_site0_unit(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn timing_err_cnt_o_vt1_pd_site0_unit(self) -> u32 { get(self.0, 16, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite0UnitVt2Conf2(pub u32);

impl CombPdSite0UnitVt2Conf2 {
    pub const fn monitor_edg_mod_vt2_pd_site0_unit(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_monitor_edg_mod_vt2_pd_site0_unit(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn delay_ovf_vt2_pd_site0_unit(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn timing_err_cnt_o_vt2_pd_site0_unit(self) -> u32 { get(self.0, 16, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite1UnitVt0Conf2(pub u32);

impl CombPdSite1UnitVt0Conf2 {
    pub const fn monitor_edg_mod_vt0_pd_site1_unit(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_monitor_edg_mod_vt0_pd_site1_unit(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn delay_ovf_vt0_pd_site1_unit(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn timing_err_cnt_o_vt0_pd_site1_unit(self) -> u32 { get(self.0, 16, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite1UnitVt1Conf2(pub u32);

impl CombPdSite1UnitVt1Conf2 {
    pub const fn monitor_edg_mod_vt1_pd_site1_unit(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_monitor_edg_mod_vt1_pd_site1_unit(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn delay_ovf_vt1_pd_site1_unit(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn timing_err_cnt_o_vt1_pd_site1_unit(self) -> u32 { get(self.0, 16, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite1UnitVt2Conf2(pub u32);

impl CombPdSite1UnitVt2Conf2 {
    pub const fn monitor_edg_mod_vt2_pd_site1_unit(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_monitor_edg_mod_vt2_pd_site1_unit(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn delay_ovf_vt2_pd_site1_unit(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn timing_err_cnt_o_vt2_pd_site1_unit(self) -> u32 { get(self.0, 16, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite2UnitVt0Conf2(pub u32);

impl CombPdSite2UnitVt0Conf2 {
    pub const fn monitor_edg_mod_vt0_pd_site2_unit(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_monitor_edg_mod_vt0_pd_site2_unit(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn delay_ovf_vt0_pd_site2_unit(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn timing_err_cnt_o_vt0_pd_site2_unit(self) -> u32 { get(self.0, 16, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite2UnitVt1Conf2(pub u32);

impl CombPdSite2UnitVt1Conf2 {
    pub const fn monitor_edg_mod_vt1_pd_site2_unit(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_monitor_edg_mod_vt1_pd_site2_unit(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn delay_ovf_vt1_pd_site2_unit(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn timing_err_cnt_o_vt1_pd_site2_unit(self) -> u32 { get(self.0, 16, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite2UnitVt2Conf2(pub u32);

impl CombPdSite2UnitVt2Conf2 {
    pub const fn monitor_edg_mod_vt2_pd_site2_unit(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_monitor_edg_mod_vt2_pd_site2_unit(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn delay_ovf_vt2_pd_site2_unit(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn timing_err_cnt_o_vt2_pd_site2_unit(self) -> u32 { get(self.0, 16, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite3UnitVt0Conf2(pub u32);

impl CombPdSite3UnitVt0Conf2 {
    pub const fn monitor_edg_mod_vt0_pd_site3_unit(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_monitor_edg_mod_vt0_pd_site3_unit(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn delay_ovf_vt0_pd_site3_unit(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn timing_err_cnt_o_vt0_pd_site3_unit(self) -> u32 { get(self.0, 16, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite3UnitVt1Conf2(pub u32);

impl CombPdSite3UnitVt1Conf2 {
    pub const fn monitor_edg_mod_vt1_pd_site3_unit(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_monitor_edg_mod_vt1_pd_site3_unit(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn delay_ovf_vt1_pd_site3_unit(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn timing_err_cnt_o_vt1_pd_site3_unit(self) -> u32 { get(self.0, 16, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CombPdSite3UnitVt2Conf2(pub u32);

impl CombPdSite3UnitVt2Conf2 {
    pub const fn monitor_edg_mod_vt2_pd_site3_unit(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_monitor_edg_mod_vt2_pd_site3_unit(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn delay_ovf_vt2_pd_site3_unit(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn timing_err_cnt_o_vt2_pd_site3_unit(self) -> u32 { get(self.0, 16, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ValueUpdate(pub u32);

impl ValueUpdate {
    pub const fn set_value_update(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn value_update_bypass(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_value_update_bypass(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

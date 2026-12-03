/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/pau_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Pau {
    address: usize,
}

impl Pau {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn regdma_conf(self) -> Reg<RegdmaConf, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn regdma_clk_conf(self) -> Reg<RegdmaClkConf, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn regdma_etm_ctrl(self) -> Reg<RegdmaEtmCtrl, W> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn regdma_link_addr(self, n: usize) -> Reg<RegdmaLinkAddr, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0xc + n * 0x4) } }
    pub const fn regdma_link_mac_addr(self) -> Reg<RegdmaLinkMacAddr, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn regdma_current_link_addr(self) -> Reg<RegdmaCurrentLinkAddr, R> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn regdma_backup_addr(self) -> Reg<RegdmaBackupAddr, R> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn regdma_mem_addr(self) -> Reg<RegdmaMemAddr, R> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn regdma_bkp_conf(self) -> Reg<RegdmaBkpConf, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn retention_link_base(self) -> Reg<RetentionLinkBase, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn retention_cfg(self) -> Reg<RetentionCfg, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegdmaConf(pub u32);

impl RegdmaConf {
    pub const fn flow_err(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_start(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn to_mem(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_to_mem(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn link_sel(self) -> u32 { get(self.0, 5, 2) }
    pub const fn set_link_sel(&mut self, value: u32) { set(&mut self.0, 5, 2, value) }
    pub const fn set_start_mac(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn to_mem_mac(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_to_mem_mac(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn sel_mac(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_sel_mac(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegdmaClkConf(pub u32);

impl RegdmaClkConf {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegdmaEtmCtrl(pub u32);

impl RegdmaEtmCtrl {
    pub const fn set_etm_start_0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_etm_start_1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_etm_start_2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_etm_start_3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegdmaLinkAddr(pub u32);

impl RegdmaLinkAddr {
    pub const fn link_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_link_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegdmaLinkMacAddr(pub u32);

impl RegdmaLinkMacAddr {
    pub const fn link_addr_mac(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_link_addr_mac(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegdmaCurrentLinkAddr(pub u32);

impl RegdmaCurrentLinkAddr {
    pub const fn current_link_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegdmaBackupAddr(pub u32);

impl RegdmaBackupAddr {
    pub const fn backup_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegdmaMemAddr(pub u32);

impl RegdmaMemAddr {
    pub const fn mem_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegdmaBkpConf(pub u32);

impl RegdmaBkpConf {
    pub const fn read_interval(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_read_interval(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn link_tout_thres(self) -> u32 { get(self.0, 7, 10) }
    pub const fn set_link_tout_thres(&mut self, value: u32) { set(&mut self.0, 7, 10, value) }
    pub const fn burst_limit(self) -> u32 { get(self.0, 17, 5) }
    pub const fn set_burst_limit(&mut self, value: u32) { set(&mut self.0, 17, 5, value) }
    pub const fn backup_tout_thres(self) -> u32 { get(self.0, 22, 10) }
    pub const fn set_backup_tout_thres(&mut self, value: u32) { set(&mut self.0, 22, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RetentionLinkBase(pub u32);

impl RetentionLinkBase {
    pub const fn link_base_addr(self) -> u32 { get(self.0, 0, 27) }
    pub const fn set_link_base_addr(&mut self, value: u32) { set(&mut self.0, 0, 27, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RetentionCfg(pub u32);

impl RetentionCfg {
    pub const fn ret_inv_cfg(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ret_inv_cfg(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn done_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_done_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn error_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_error_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn done_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_done_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn error_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_error_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_done_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_error_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn done_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn error_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

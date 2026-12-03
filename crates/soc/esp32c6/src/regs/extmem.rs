/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/extmem_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Extmem {
    address: usize,
}

impl Extmem {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn l1_cache_ctrl(self) -> Reg<L1CacheCtrl, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn l1_cache_wrap_around_ctrl(self) -> Reg<L1CacheWrapAroundCtrl, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn l1_cache_tag_mem_power_ctrl(self) -> Reg<L1CacheTagMemPowerCtrl, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn l1_cache_data_mem_power_ctrl(self) -> Reg<L1CacheDataMemPowerCtrl, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn l1_cache_freeze_ctrl(self) -> Reg<L1CacheFreezeCtrl, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn l1_cache_data_mem_acs_conf(self) -> Reg<L1CacheDataMemAcsConf, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn l1_cache_tag_mem_acs_conf(self) -> Reg<L1CacheTagMemAcsConf, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn l1_cache_prelock_conf(self) -> Reg<L1CachePrelockConf, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn l1_cache_prelock_sct_addr(self, n: usize) -> Reg<L1CachePrelockSctAddr, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x7c + n * 0x4) } }
    pub const fn l1_cache_prelock_sct_size(self) -> Reg<L1CachePrelockSctSize, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn l1_cache_lock_ctrl(self) -> Reg<L1CacheLockCtrl, RW> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn l1_cache_lock_map(self) -> Reg<L1CacheLockMap, RW> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn l1_cache_lock_addr(self) -> Reg<L1CacheLockAddr, RW> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn l1_cache_lock_size(self) -> Reg<L1CacheLockSize, RW> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn l1_cache_sync_ctrl(self) -> Reg<L1CacheSyncCtrl, RW> { unsafe { Reg::new(self.address + 0x98) } }
    pub const fn l1_cache_sync_map(self) -> Reg<L1CacheSyncMap, RW> { unsafe { Reg::new(self.address + 0x9c) } }
    pub const fn l1_cache_sync_addr(self) -> Reg<L1CacheSyncAddr, RW> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn l1_cache_sync_size(self) -> Reg<L1CacheSyncSize, RW> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn l1_cache_preload_ctrl(self) -> Reg<L1CachePreloadCtrl, RW> { unsafe { Reg::new(self.address + 0xd8) } }
    pub const fn l1_dcache_preload_addr(self) -> Reg<L1DcachePreloadAddr, RW> { unsafe { Reg::new(self.address + 0xdc) } }
    pub const fn l1_dcache_preload_size(self) -> Reg<L1DcachePreloadSize, RW> { unsafe { Reg::new(self.address + 0xe0) } }
    pub const fn l1_cache_autoload_ctrl(self) -> Reg<L1CacheAutoloadCtrl, RW> { unsafe { Reg::new(self.address + 0x134) } }
    pub const fn l1_cache_autoload_sct_addr(self, n: usize) -> Reg<L1CacheAutoloadSctAddr, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x138 + n * 0x8) } }
    pub const fn l1_cache_autoload_sct_size(self, n: usize) -> Reg<L1CacheAutoloadSctSize, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x13c + n * 0x8) } }
    pub const fn l1_cache_acs_cnt_int_ena(self) -> Reg<L1CacheAcsCntIntEna, RW> { unsafe { Reg::new(self.address + 0x158) } }
    pub const fn l1_cache_acs_cnt_int_clr(self) -> Reg<L1CacheAcsCntIntClr, W> { unsafe { Reg::new(self.address + 0x15c) } }
    pub const fn l1_cache_acs_cnt_int_raw(self) -> Reg<L1CacheAcsCntIntRaw, RW> { unsafe { Reg::new(self.address + 0x160) } }
    pub const fn l1_cache_acs_cnt_int_st(self) -> Reg<L1CacheAcsCntIntSt, R> { unsafe { Reg::new(self.address + 0x164) } }
    pub const fn l1_cache_acs_fail_int_ena(self) -> Reg<L1CacheAcsFailIntEna, RW> { unsafe { Reg::new(self.address + 0x168) } }
    pub const fn l1_cache_acs_fail_int_clr(self) -> Reg<L1CacheAcsFailIntClr, W> { unsafe { Reg::new(self.address + 0x16c) } }
    pub const fn l1_cache_acs_fail_int_raw(self) -> Reg<L1CacheAcsFailIntRaw, RW> { unsafe { Reg::new(self.address + 0x170) } }
    pub const fn l1_cache_acs_fail_int_st(self) -> Reg<L1CacheAcsFailIntSt, R> { unsafe { Reg::new(self.address + 0x174) } }
    pub const fn l1_cache_acs_cnt_ctrl(self) -> Reg<L1CacheAcsCntCtrl, RW> { unsafe { Reg::new(self.address + 0x178) } }
    pub const fn l1_ibus_acs_hit_cnt(self) -> Reg<L1IbusAcsHitCnt, R> { unsafe { Reg::new(self.address + 0x1bc) } }
    pub const fn l1_ibus_acs_miss_cnt(self) -> Reg<L1IbusAcsMissCnt, R> { unsafe { Reg::new(self.address + 0x1c0) } }
    pub const fn l1_ibus_acs_conflict_cnt(self) -> Reg<L1IbusAcsConflictCnt, R> { unsafe { Reg::new(self.address + 0x1c4) } }
    pub const fn l1_ibus_acs_nxtlvl_cnt(self) -> Reg<L1IbusAcsNxtlvlCnt, R> { unsafe { Reg::new(self.address + 0x1c8) } }
    pub const fn l1_dbus_acs_hit_cnt(self) -> Reg<L1DbusAcsHitCnt, R> { unsafe { Reg::new(self.address + 0x1cc) } }
    pub const fn l1_dbus_acs_miss_cnt(self) -> Reg<L1DbusAcsMissCnt, R> { unsafe { Reg::new(self.address + 0x1d0) } }
    pub const fn l1_dbus_acs_conflict_cnt(self) -> Reg<L1DbusAcsConflictCnt, R> { unsafe { Reg::new(self.address + 0x1d4) } }
    pub const fn l1_dbus_acs_nxtlvl_cnt(self) -> Reg<L1DbusAcsNxtlvlCnt, R> { unsafe { Reg::new(self.address + 0x1d8) } }
    pub const fn l1_cache_acs_fail_id_attr(self) -> Reg<L1CacheAcsFailIdAttr, R> { unsafe { Reg::new(self.address + 0x21c) } }
    pub const fn l1_cache_acs_fail_addr(self) -> Reg<L1CacheAcsFailAddr, R> { unsafe { Reg::new(self.address + 0x220) } }
    pub const fn l1_cache_sync_preload_int_ena(self) -> Reg<L1CacheSyncPreloadIntEna, RW> { unsafe { Reg::new(self.address + 0x224) } }
    pub const fn l1_cache_sync_preload_int_clr(self) -> Reg<L1CacheSyncPreloadIntClr, W> { unsafe { Reg::new(self.address + 0x228) } }
    pub const fn l1_cache_sync_preload_int_raw(self) -> Reg<L1CacheSyncPreloadIntRaw, RW> { unsafe { Reg::new(self.address + 0x22c) } }
    pub const fn l1_cache_sync_preload_int_st(self) -> Reg<L1CacheSyncPreloadIntSt, R> { unsafe { Reg::new(self.address + 0x230) } }
    pub const fn l1_cache_sync_preload_exception(self) -> Reg<L1CacheSyncPreloadException, R> { unsafe { Reg::new(self.address + 0x234) } }
    pub const fn l1_cache_sync_rst_ctrl(self) -> Reg<L1CacheSyncRstCtrl, RW> { unsafe { Reg::new(self.address + 0x238) } }
    pub const fn l1_cache_preload_rst_ctrl(self) -> Reg<L1CachePreloadRstCtrl, RW> { unsafe { Reg::new(self.address + 0x23c) } }
    pub const fn l1_cache_autoload_buf_clr_ctrl(self) -> Reg<L1CacheAutoloadBufClrCtrl, RW> { unsafe { Reg::new(self.address + 0x240) } }
    pub const fn l1_unallocate_buffer_clear(self) -> Reg<L1UnallocateBufferClear, RW> { unsafe { Reg::new(self.address + 0x244) } }
    pub const fn l1_cache_object_ctrl(self) -> Reg<L1CacheObjectCtrl, RW> { unsafe { Reg::new(self.address + 0x248) } }
    pub const fn l1_cache_way_object(self) -> Reg<L1CacheWayObject, RW> { unsafe { Reg::new(self.address + 0x24c) } }
    pub const fn l1_cache_vaddr(self) -> Reg<L1CacheVaddr, RW> { unsafe { Reg::new(self.address + 0x250) } }
    pub const fn l1_cache_debug_bus(self) -> Reg<L1CacheDebugBus, RW> { unsafe { Reg::new(self.address + 0x254) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheCtrl(pub u32);

impl L1CacheCtrl {
    pub const fn l1_cache_shut_dbus(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_cache_shut_dbus(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_cache_shut_ibus(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_cache_shut_ibus(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_cache_undef_op(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_l1_cache_undef_op(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheWrapAroundCtrl(pub u32);

impl L1CacheWrapAroundCtrl {
    pub const fn l1_cache_wrap(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_cache_wrap(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheTagMemPowerCtrl(pub u32);

impl L1CacheTagMemPowerCtrl {
    pub const fn l1_cache_tag_mem_force_pu(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_l1_cache_tag_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn l1_cache_tag_mem_force_pd(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_l1_cache_tag_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn l1_cache_tag_mem_force_on(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_l1_cache_tag_mem_force_on(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheDataMemPowerCtrl(pub u32);

impl L1CacheDataMemPowerCtrl {
    pub const fn l1_cache_data_mem_force_pu(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_l1_cache_data_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn l1_cache_data_mem_force_pd(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_l1_cache_data_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn l1_cache_data_mem_force_on(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_l1_cache_data_mem_force_on(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheFreezeCtrl(pub u32);

impl L1CacheFreezeCtrl {
    pub const fn l1_cache_freeze_done(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn l1_cache_freeze_mode(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_l1_cache_freeze_mode(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn l1_cache_freeze_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_l1_cache_freeze_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheDataMemAcsConf(pub u32);

impl L1CacheDataMemAcsConf {
    pub const fn l1_cache_data_mem_wr_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_l1_cache_data_mem_wr_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn l1_cache_data_mem_rd_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_l1_cache_data_mem_rd_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheTagMemAcsConf(pub u32);

impl L1CacheTagMemAcsConf {
    pub const fn l1_cache_tag_mem_wr_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_l1_cache_tag_mem_wr_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn l1_cache_tag_mem_rd_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_l1_cache_tag_mem_rd_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CachePrelockConf(pub u32);

impl L1CachePrelockConf {
    pub const fn l1_cache_prelock_sct1_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_cache_prelock_sct1_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_cache_prelock_sct0_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_cache_prelock_sct0_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CachePrelockSctAddr(pub u32);

impl L1CachePrelockSctAddr {
    pub const fn l1_cache_prelock_sct_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l1_cache_prelock_sct_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CachePrelockSctSize(pub u32);

impl L1CachePrelockSctSize {
    pub const fn l1_cache_prelock_sct1_size(self) -> u32 { get(self.0, 16, 14) }
    pub const fn set_l1_cache_prelock_sct1_size(&mut self, value: u32) { set(&mut self.0, 16, 14, value) }
    pub const fn l1_cache_prelock_sct0_size(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_l1_cache_prelock_sct0_size(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheLockCtrl(pub u32);

impl L1CacheLockCtrl {
    pub const fn l1_cache_lock_done(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_cache_unlock_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_cache_unlock_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_cache_lock_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_cache_lock_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheLockMap(pub u32);

impl L1CacheLockMap {
    pub const fn l1_cache_lock_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_l1_cache_lock_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheLockAddr(pub u32);

impl L1CacheLockAddr {
    pub const fn l1_cache_lock_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l1_cache_lock_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheLockSize(pub u32);

impl L1CacheLockSize {
    pub const fn l1_cache_lock_size(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_l1_cache_lock_size(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheSyncCtrl(pub u32);

impl L1CacheSyncCtrl {
    pub const fn l1_cache_sync_done(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn l1_cache_writeback_invalidate_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_l1_cache_writeback_invalidate_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn l1_cache_writeback_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_l1_cache_writeback_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn l1_cache_clean_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_cache_clean_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_cache_invalidate_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_cache_invalidate_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheSyncMap(pub u32);

impl L1CacheSyncMap {
    pub const fn l1_cache_sync_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_l1_cache_sync_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheSyncAddr(pub u32);

impl L1CacheSyncAddr {
    pub const fn l1_cache_sync_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l1_cache_sync_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheSyncSize(pub u32);

impl L1CacheSyncSize {
    pub const fn l1_cache_sync_size(self) -> u32 { get(self.0, 0, 24) }
    pub const fn set_l1_cache_sync_size(&mut self, value: u32) { set(&mut self.0, 0, 24, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CachePreloadCtrl(pub u32);

impl L1CachePreloadCtrl {
    pub const fn l1_cache_preload_rgid(self) -> u32 { get(self.0, 3, 4) }
    pub const fn l1_cache_preload_order(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_l1_cache_preload_order(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn l1_cache_preload_done(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_cache_preload_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_cache_preload_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DcachePreloadAddr(pub u32);

impl L1DcachePreloadAddr {
    pub const fn l1_cache_preload_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l1_cache_preload_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DcachePreloadSize(pub u32);

impl L1DcachePreloadSize {
    pub const fn l1_cache_preload_size(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_l1_cache_preload_size(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAutoloadCtrl(pub u32);

impl L1CacheAutoloadCtrl {
    pub const fn l1_cache_autoload_sct1_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_l1_cache_autoload_sct1_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn l1_cache_autoload_sct0_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_l1_cache_autoload_sct0_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn l1_cache_autoload_trigger_mode(self) -> u32 { get(self.0, 3, 2) }
    pub const fn set_l1_cache_autoload_trigger_mode(&mut self, value: u32) { set(&mut self.0, 3, 2, value) }
    pub const fn l1_cache_autoload_order(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_l1_cache_autoload_order(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn l1_cache_autoload_done(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_cache_autoload_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_cache_autoload_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAutoloadSctAddr(pub u32);

impl L1CacheAutoloadSctAddr {
    pub const fn l1_cache_autoload_sct_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l1_cache_autoload_sct_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAutoloadSctSize(pub u32);

impl L1CacheAutoloadSctSize {
    pub const fn l1_cache_autoload_sct_size(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_l1_cache_autoload_sct_size(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsCntIntEna(pub u32);

impl L1CacheAcsCntIntEna {
    pub const fn l1_dbus_ovf_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l1_dbus_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn l1_ibus_ovf_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_ibus_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsCntIntClr(pub u32);

impl L1CacheAcsCntIntClr {
    pub const fn set_l1_dbus_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_l1_ibus_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsCntIntRaw(pub u32);

impl L1CacheAcsCntIntRaw {
    pub const fn l1_dbus_ovf_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l1_dbus_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn l1_ibus_ovf_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_ibus_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsCntIntSt(pub u32);

impl L1CacheAcsCntIntSt {
    pub const fn l1_dbus_ovf_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn l1_ibus_ovf_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsFailIntEna(pub u32);

impl L1CacheAcsFailIntEna {
    pub const fn l1_cache_fail_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_cache_fail_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsFailIntClr(pub u32);

impl L1CacheAcsFailIntClr {
    pub const fn set_l1_cache_fail_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsFailIntRaw(pub u32);

impl L1CacheAcsFailIntRaw {
    pub const fn l1_cache_fail_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_cache_fail_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsFailIntSt(pub u32);

impl L1CacheAcsFailIntSt {
    pub const fn l1_cache_fail_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsCntCtrl(pub u32);

impl L1CacheAcsCntCtrl {
    pub const fn set_l1_dbus_cnt_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_l1_ibus_cnt_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn l1_dbus_cnt_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l1_dbus_cnt_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn l1_ibus_cnt_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_ibus_cnt_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1IbusAcsHitCnt(pub u32);

impl L1IbusAcsHitCnt {
    pub const fn l1_ibus_hit_cnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1IbusAcsMissCnt(pub u32);

impl L1IbusAcsMissCnt {
    pub const fn l1_ibus_miss_cnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1IbusAcsConflictCnt(pub u32);

impl L1IbusAcsConflictCnt {
    pub const fn l1_ibus_conflict_cnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1IbusAcsNxtlvlCnt(pub u32);

impl L1IbusAcsNxtlvlCnt {
    pub const fn l1_ibus_nxtlvl_cnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DbusAcsHitCnt(pub u32);

impl L1DbusAcsHitCnt {
    pub const fn l1_dbus_hit_cnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DbusAcsMissCnt(pub u32);

impl L1DbusAcsMissCnt {
    pub const fn l1_dbus_miss_cnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DbusAcsConflictCnt(pub u32);

impl L1DbusAcsConflictCnt {
    pub const fn l1_dbus_conflict_cnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DbusAcsNxtlvlCnt(pub u32);

impl L1DbusAcsNxtlvlCnt {
    pub const fn l1_dbus_nxtlvl_cnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsFailIdAttr(pub u32);

impl L1CacheAcsFailIdAttr {
    pub const fn l1_cache_fail_attr(self) -> u32 { get(self.0, 16, 16) }
    pub const fn l1_cache_fail_id(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsFailAddr(pub u32);

impl L1CacheAcsFailAddr {
    pub const fn l1_cache_fail_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheSyncPreloadIntEna(pub u32);

impl L1CacheSyncPreloadIntEna {
    pub const fn l1_cache_sync_err_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_l1_cache_sync_err_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn l1_cache_pld_err_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_l1_cache_pld_err_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn l1_cache_sync_done_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_l1_cache_sync_done_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn l1_cache_pld_done_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_cache_pld_done_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheSyncPreloadIntClr(pub u32);

impl L1CacheSyncPreloadIntClr {
    pub const fn set_l1_cache_sync_err_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_l1_cache_pld_err_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_l1_cache_sync_done_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_l1_cache_pld_done_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheSyncPreloadIntRaw(pub u32);

impl L1CacheSyncPreloadIntRaw {
    pub const fn l1_cache_sync_err_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_l1_cache_sync_err_int_raw(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn l1_cache_pld_err_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_l1_cache_pld_err_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn l1_cache_sync_done_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_l1_cache_sync_done_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn l1_cache_pld_done_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_cache_pld_done_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheSyncPreloadIntSt(pub u32);

impl L1CacheSyncPreloadIntSt {
    pub const fn l1_cache_sync_err_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn l1_cache_pld_err_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn l1_cache_sync_done_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn l1_cache_pld_done_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheSyncPreloadException(pub u32);

impl L1CacheSyncPreloadException {
    pub const fn l1_cache_sync_err_code(self) -> u32 { get(self.0, 12, 2) }
    pub const fn l1_cache_pld_err_code(self) -> u32 { get(self.0, 8, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheSyncRstCtrl(pub u32);

impl L1CacheSyncRstCtrl {
    pub const fn l1_cache_sync_rst(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_cache_sync_rst(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CachePreloadRstCtrl(pub u32);

impl L1CachePreloadRstCtrl {
    pub const fn l1_cache_pld_rst(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_cache_pld_rst(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAutoloadBufClrCtrl(pub u32);

impl L1CacheAutoloadBufClrCtrl {
    pub const fn l1_cache_ald_buf_clr(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_cache_ald_buf_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1UnallocateBufferClear(pub u32);

impl L1UnallocateBufferClear {
    pub const fn l1_cache_unalloc_clr(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_cache_unalloc_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheObjectCtrl(pub u32);

impl L1CacheObjectCtrl {
    pub const fn l1_cache_mem_object(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_l1_cache_mem_object(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn l1_cache_tag_object(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_cache_tag_object(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheWayObject(pub u32);

impl L1CacheWayObject {
    pub const fn l1_cache_way_object(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_l1_cache_way_object(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheVaddr(pub u32);

impl L1CacheVaddr {
    pub const fn l1_cache_vaddr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l1_cache_vaddr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheDebugBus(pub u32);

impl L1CacheDebugBus {
    pub const fn l1_cache_debug_bus(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l1_cache_debug_bus(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

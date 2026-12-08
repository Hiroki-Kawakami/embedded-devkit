/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/cache_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Cache {
    address: usize,
}

impl Cache {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn l1_icache_ctrl(self) -> Reg<L1IcacheCtrl, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn l1_dcache_ctrl(self) -> Reg<L1DcacheCtrl, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn l1_bypass_cache_conf(self) -> Reg<L1BypassCacheConf, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn l1_cache_atomic_conf(self) -> Reg<L1CacheAtomicConf, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn l1_icache_cachesize_conf(self) -> Reg<L1IcacheCachesizeConf, R> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn l1_icache_blocksize_conf(self) -> Reg<L1IcacheBlocksizeConf, R> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn l1_dcache_cachesize_conf(self) -> Reg<L1DcacheCachesizeConf, R> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn l1_dcache_blocksize_conf(self) -> Reg<L1DcacheBlocksizeConf, R> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn l1_cache_wrap_around_ctrl(self) -> Reg<L1CacheWrapAroundCtrl, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn l1_cache_tag_mem_power_ctrl(self) -> Reg<L1CacheTagMemPowerCtrl, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn l1_cache_data_mem_power_ctrl(self) -> Reg<L1CacheDataMemPowerCtrl, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn l1_cache_freeze_ctrl(self) -> Reg<L1CacheFreezeCtrl, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn l1_cache_data_mem_acs_conf(self) -> Reg<L1CacheDataMemAcsConf, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn l1_cache_tag_mem_acs_conf(self) -> Reg<L1CacheTagMemAcsConf, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn l1_icache0_prelock_conf(self) -> Reg<L1Icache0PrelockConf, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn l1_icache0_prelock_sct_addr(self, n: usize) -> Reg<L1Icache0PrelockSctAddr, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x3c + n * 0x4) } }
    pub const fn l1_icache0_prelock_sct_size(self) -> Reg<L1Icache0PrelockSctSize, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn l1_icache1_prelock_conf(self) -> Reg<L1Icache1PrelockConf, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn l1_icache1_prelock_sct_addr(self, n: usize) -> Reg<L1Icache1PrelockSctAddr, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x4c + n * 0x4) } }
    pub const fn l1_icache1_prelock_sct_size(self) -> Reg<L1Icache1PrelockSctSize, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn l1_icache2_prelock_conf(self) -> Reg<L1Icache2PrelockConf, R> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn l1_icache2_prelock_sct_addr(self, n: usize) -> Reg<L1Icache2PrelockSctAddr, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x5c + n * 0x4) } }
    pub const fn l1_icache2_prelock_sct_size(self) -> Reg<L1Icache2PrelockSctSize, R> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn l1_icache3_prelock_conf(self) -> Reg<L1Icache3PrelockConf, R> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn l1_icache3_prelock_sct_addr(self, n: usize) -> Reg<L1Icache3PrelockSctAddr, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x6c + n * 0x4) } }
    pub const fn l1_icache3_prelock_sct_size(self) -> Reg<L1Icache3PrelockSctSize, R> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn l1_dcache_prelock_conf(self) -> Reg<L1DcachePrelockConf, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn l1_dcache_prelock_sct_addr(self, n: usize) -> Reg<L1DcachePrelockSctAddr, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x7c + n * 0x4) } }
    pub const fn l1_dcache_prelock_sct_size(self) -> Reg<L1DcachePrelockSctSize, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn lock_ctrl(self) -> Reg<LockCtrl, RW> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn lock_map(self) -> Reg<LockMap, RW> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn lock_addr(self) -> Reg<LockAddr, RW> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn lock_size(self) -> Reg<LockSize, RW> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn sync_ctrl(self) -> Reg<SyncCtrl, RW> { unsafe { Reg::new(self.address + 0x98) } }
    pub const fn sync_map(self) -> Reg<SyncMap, RW> { unsafe { Reg::new(self.address + 0x9c) } }
    pub const fn sync_addr(self) -> Reg<SyncAddr, RW> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn sync_size(self) -> Reg<SyncSize, RW> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn l1_icache0_preload_ctrl(self) -> Reg<L1Icache0PreloadCtrl, RW> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn l1_icache0_preload_addr(self) -> Reg<L1Icache0PreloadAddr, RW> { unsafe { Reg::new(self.address + 0xac) } }
    pub const fn l1_icache0_preload_size(self) -> Reg<L1Icache0PreloadSize, RW> { unsafe { Reg::new(self.address + 0xb0) } }
    pub const fn l1_icache1_preload_ctrl(self) -> Reg<L1Icache1PreloadCtrl, RW> { unsafe { Reg::new(self.address + 0xb4) } }
    pub const fn l1_icache1_preload_addr(self) -> Reg<L1Icache1PreloadAddr, RW> { unsafe { Reg::new(self.address + 0xb8) } }
    pub const fn l1_icache1_preload_size(self) -> Reg<L1Icache1PreloadSize, RW> { unsafe { Reg::new(self.address + 0xbc) } }
    pub const fn l1_icache2_preload_ctrl(self) -> Reg<L1Icache2PreloadCtrl, R> { unsafe { Reg::new(self.address + 0xc0) } }
    pub const fn l1_icache2_preload_addr(self) -> Reg<L1Icache2PreloadAddr, R> { unsafe { Reg::new(self.address + 0xc4) } }
    pub const fn l1_icache2_preload_size(self) -> Reg<L1Icache2PreloadSize, R> { unsafe { Reg::new(self.address + 0xc8) } }
    pub const fn l1_icache3_preload_ctrl(self) -> Reg<L1Icache3PreloadCtrl, R> { unsafe { Reg::new(self.address + 0xcc) } }
    pub const fn l1_icache3_preload_addr(self) -> Reg<L1Icache3PreloadAddr, R> { unsafe { Reg::new(self.address + 0xd0) } }
    pub const fn l1_icache3_preload_size(self) -> Reg<L1Icache3PreloadSize, R> { unsafe { Reg::new(self.address + 0xd4) } }
    pub const fn l1_dcache_preload_ctrl(self) -> Reg<L1DcachePreloadCtrl, RW> { unsafe { Reg::new(self.address + 0xd8) } }
    pub const fn l1_dcache_preload_addr(self) -> Reg<L1DcachePreloadAddr, RW> { unsafe { Reg::new(self.address + 0xdc) } }
    pub const fn l1_dcache_preload_size(self) -> Reg<L1DcachePreloadSize, RW> { unsafe { Reg::new(self.address + 0xe0) } }
    pub const fn l1_icache0_autoload_ctrl(self) -> Reg<L1Icache0AutoloadCtrl, RW> { unsafe { Reg::new(self.address + 0xe4) } }
    pub const fn l1_icache0_autoload_sct_addr(self, n: usize) -> Reg<L1Icache0AutoloadSctAddr, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xe8 + n * 0x8) } }
    pub const fn l1_icache0_autoload_sct_size(self, n: usize) -> Reg<L1Icache0AutoloadSctSize, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xec + n * 0x8) } }
    pub const fn l1_icache1_autoload_ctrl(self) -> Reg<L1Icache1AutoloadCtrl, RW> { unsafe { Reg::new(self.address + 0xf8) } }
    pub const fn l1_icache1_autoload_sct_addr(self, n: usize) -> Reg<L1Icache1AutoloadSctAddr, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xfc + n * 0x8) } }
    pub const fn l1_icache1_autoload_sct_size(self, n: usize) -> Reg<L1Icache1AutoloadSctSize, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x100 + n * 0x8) } }
    pub const fn l1_icache2_autoload_ctrl(self) -> Reg<L1Icache2AutoloadCtrl, R> { unsafe { Reg::new(self.address + 0x10c) } }
    pub const fn l1_icache2_autoload_sct_addr(self, n: usize) -> Reg<L1Icache2AutoloadSctAddr, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x110 + n * 0x8) } }
    pub const fn l1_icache2_autoload_sct_size(self, n: usize) -> Reg<L1Icache2AutoloadSctSize, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x114 + n * 0x8) } }
    pub const fn l1_icache3_autoload_ctrl(self) -> Reg<L1Icache3AutoloadCtrl, R> { unsafe { Reg::new(self.address + 0x120) } }
    pub const fn l1_icache3_autoload_sct_addr(self, n: usize) -> Reg<L1Icache3AutoloadSctAddr, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x124 + n * 0x8) } }
    pub const fn l1_icache3_autoload_sct_size(self, n: usize) -> Reg<L1Icache3AutoloadSctSize, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x128 + n * 0x8) } }
    pub const fn l1_dcache_autoload_ctrl(self) -> Reg<L1DcacheAutoloadCtrl, RW> { unsafe { Reg::new(self.address + 0x134) } }
    pub const fn l1_dcache_autoload_sct_addr(self, n: usize) -> Reg<L1DcacheAutoloadSctAddr, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x138 + n * 0x8) } }
    pub const fn l1_dcache_autoload_sct_size(self, n: usize) -> Reg<L1DcacheAutoloadSctSize, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x13c + n * 0x8) } }
    pub const fn l1_cache_acs_cnt_int_ena(self) -> Reg<L1CacheAcsCntIntEna, RW> { unsafe { Reg::new(self.address + 0x158) } }
    pub const fn l1_cache_acs_cnt_int_clr(self) -> Reg<L1CacheAcsCntIntClr, RW> { unsafe { Reg::new(self.address + 0x15c) } }
    pub const fn l1_cache_acs_cnt_int_raw(self) -> Reg<L1CacheAcsCntIntRaw, RW> { unsafe { Reg::new(self.address + 0x160) } }
    pub const fn l1_cache_acs_cnt_int_st(self) -> Reg<L1CacheAcsCntIntSt, R> { unsafe { Reg::new(self.address + 0x164) } }
    pub const fn l1_cache_acs_fail_ctrl(self) -> Reg<L1CacheAcsFailCtrl, RW> { unsafe { Reg::new(self.address + 0x168) } }
    pub const fn l1_cache_acs_fail_int_ena(self) -> Reg<L1CacheAcsFailIntEna, RW> { unsafe { Reg::new(self.address + 0x16c) } }
    pub const fn l1_cache_acs_fail_int_clr(self) -> Reg<L1CacheAcsFailIntClr, RW> { unsafe { Reg::new(self.address + 0x170) } }
    pub const fn l1_cache_acs_fail_int_raw(self) -> Reg<L1CacheAcsFailIntRaw, RW> { unsafe { Reg::new(self.address + 0x174) } }
    pub const fn l1_cache_acs_fail_int_st(self) -> Reg<L1CacheAcsFailIntSt, R> { unsafe { Reg::new(self.address + 0x178) } }
    pub const fn l1_cache_acs_cnt_ctrl(self) -> Reg<L1CacheAcsCntCtrl, RW> { unsafe { Reg::new(self.address + 0x17c) } }
    pub const fn l1_ibus_acs_hit_cnt(self, n: usize) -> Reg<L1IbusAcsHitCnt, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x180 + n * 0x10) } }
    pub const fn l1_ibus_acs_miss_cnt(self, n: usize) -> Reg<L1IbusAcsMissCnt, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x184 + n * 0x10) } }
    pub const fn l1_ibus_acs_conflict_cnt(self, n: usize) -> Reg<L1IbusAcsConflictCnt, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x188 + n * 0x10) } }
    pub const fn l1_ibus_acs_nxtlvl_rd_cnt(self, n: usize) -> Reg<L1IbusAcsNxtlvlRdCnt, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x18c + n * 0x10) } }
    pub const fn l1_dbus_acs_hit_cnt(self, n: usize) -> Reg<L1DbusAcsHitCnt, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x1c0 + n * 0x14) } }
    pub const fn l1_dbus_acs_miss_cnt(self, n: usize) -> Reg<L1DbusAcsMissCnt, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x1c4 + n * 0x14) } }
    pub const fn l1_dbus_acs_conflict_cnt(self, n: usize) -> Reg<L1DbusAcsConflictCnt, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x1c8 + n * 0x14) } }
    pub const fn l1_dbus_acs_nxtlvl_rd_cnt(self, n: usize) -> Reg<L1DbusAcsNxtlvlRdCnt, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x1cc + n * 0x14) } }
    pub const fn l1_dbus_acs_nxtlvl_wr_cnt(self, n: usize) -> Reg<L1DbusAcsNxtlvlWrCnt, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x1d0 + n * 0x14) } }
    pub const fn l1_icache_acs_fail_id_attr(self, n: usize) -> Reg<L1IcacheAcsFailIdAttr, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x210 + n * 0x8) } }
    pub const fn l1_icache_acs_fail_addr(self, n: usize) -> Reg<L1IcacheAcsFailAddr, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x214 + n * 0x8) } }
    pub const fn l1_dcache_acs_fail_id_attr(self) -> Reg<L1DcacheAcsFailIdAttr, R> { unsafe { Reg::new(self.address + 0x230) } }
    pub const fn l1_dcache_acs_fail_addr(self) -> Reg<L1DcacheAcsFailAddr, R> { unsafe { Reg::new(self.address + 0x234) } }
    pub const fn sync_l1_cache_preload_int_ena(self) -> Reg<SyncL1CachePreloadIntEna, RW> { unsafe { Reg::new(self.address + 0x238) } }
    pub const fn sync_l1_cache_preload_int_clr(self) -> Reg<SyncL1CachePreloadIntClr, RW> { unsafe { Reg::new(self.address + 0x23c) } }
    pub const fn sync_l1_cache_preload_int_raw(self) -> Reg<SyncL1CachePreloadIntRaw, RW> { unsafe { Reg::new(self.address + 0x240) } }
    pub const fn sync_l1_cache_preload_int_st(self) -> Reg<SyncL1CachePreloadIntSt, R> { unsafe { Reg::new(self.address + 0x244) } }
    pub const fn sync_l1_cache_preload_exception(self) -> Reg<SyncL1CachePreloadException, R> { unsafe { Reg::new(self.address + 0x248) } }
    pub const fn l1_cache_sync_rst_ctrl(self) -> Reg<L1CacheSyncRstCtrl, RW> { unsafe { Reg::new(self.address + 0x24c) } }
    pub const fn l1_cache_preload_rst_ctrl(self) -> Reg<L1CachePreloadRstCtrl, RW> { unsafe { Reg::new(self.address + 0x250) } }
    pub const fn l1_cache_autoload_buf_clr_ctrl(self) -> Reg<L1CacheAutoloadBufClrCtrl, RW> { unsafe { Reg::new(self.address + 0x254) } }
    pub const fn l1_unallocate_buffer_clear(self) -> Reg<L1UnallocateBufferClear, RW> { unsafe { Reg::new(self.address + 0x258) } }
    pub const fn l1_cache_object_ctrl(self) -> Reg<L1CacheObjectCtrl, RW> { unsafe { Reg::new(self.address + 0x25c) } }
    pub const fn l_cache_way_object(self, n: usize) -> Reg<LCacheWayObject, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x260 + (n - 1) * 0x164) } }
    pub const fn l_cache_vaddr(self, n: usize) -> Reg<LCacheVaddr, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x264 + (n - 1) * 0x164) } }
    pub const fn l_cache_debug_bus(self, n: usize) -> Reg<LCacheDebugBus, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x268 + (n - 1) * 0x164) } }
    pub const fn l2_cache_ctrl(self) -> Reg<L2CacheCtrl, RW> { unsafe { Reg::new(self.address + 0x270) } }
    pub const fn l2_bypass_cache_conf(self) -> Reg<L2BypassCacheConf, RW> { unsafe { Reg::new(self.address + 0x274) } }
    pub const fn l2_cache_cachesize_conf(self) -> Reg<L2CacheCachesizeConf, RW> { unsafe { Reg::new(self.address + 0x278) } }
    pub const fn l2_cache_blocksize_conf(self) -> Reg<L2CacheBlocksizeConf, RW> { unsafe { Reg::new(self.address + 0x27c) } }
    pub const fn l2_cache_wrap_around_ctrl(self) -> Reg<L2CacheWrapAroundCtrl, RW> { unsafe { Reg::new(self.address + 0x280) } }
    pub const fn l2_cache_tag_mem_power_ctrl(self) -> Reg<L2CacheTagMemPowerCtrl, RW> { unsafe { Reg::new(self.address + 0x284) } }
    pub const fn l2_cache_data_mem_power_ctrl(self) -> Reg<L2CacheDataMemPowerCtrl, RW> { unsafe { Reg::new(self.address + 0x288) } }
    pub const fn l2_cache_freeze_ctrl(self) -> Reg<L2CacheFreezeCtrl, RW> { unsafe { Reg::new(self.address + 0x28c) } }
    pub const fn l2_cache_data_mem_acs_conf(self) -> Reg<L2CacheDataMemAcsConf, RW> { unsafe { Reg::new(self.address + 0x290) } }
    pub const fn l2_cache_tag_mem_acs_conf(self) -> Reg<L2CacheTagMemAcsConf, RW> { unsafe { Reg::new(self.address + 0x294) } }
    pub const fn l2_cache_prelock_conf(self) -> Reg<L2CachePrelockConf, RW> { unsafe { Reg::new(self.address + 0x298) } }
    pub const fn l2_cache_prelock_sct_addr(self, n: usize) -> Reg<L2CachePrelockSctAddr, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x29c + n * 0x4) } }
    pub const fn l2_cache_prelock_sct_size(self) -> Reg<L2CachePrelockSctSize, RW> { unsafe { Reg::new(self.address + 0x2a4) } }
    pub const fn l2_cache_preload_ctrl(self) -> Reg<L2CachePreloadCtrl, RW> { unsafe { Reg::new(self.address + 0x2a8) } }
    pub const fn l2_cache_preload_addr(self) -> Reg<L2CachePreloadAddr, RW> { unsafe { Reg::new(self.address + 0x2ac) } }
    pub const fn l2_cache_preload_size(self) -> Reg<L2CachePreloadSize, RW> { unsafe { Reg::new(self.address + 0x2b0) } }
    pub const fn l2_cache_autoload_ctrl(self) -> Reg<L2CacheAutoloadCtrl, RW> { unsafe { Reg::new(self.address + 0x2b4) } }
    pub const fn l2_cache_autoload_sct_addr(self, n: usize) -> Reg<L2CacheAutoloadSctAddr, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x2b8 + n * 0x8) } }
    pub const fn l2_cache_autoload_sct_size(self, n: usize) -> Reg<L2CacheAutoloadSctSize, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x2bc + n * 0x8) } }
    pub const fn l2_cache_acs_cnt_int_ena(self) -> Reg<L2CacheAcsCntIntEna, RW> { unsafe { Reg::new(self.address + 0x2d8) } }
    pub const fn l2_cache_acs_cnt_int_clr(self) -> Reg<L2CacheAcsCntIntClr, RW> { unsafe { Reg::new(self.address + 0x2dc) } }
    pub const fn l2_cache_acs_cnt_int_raw(self) -> Reg<L2CacheAcsCntIntRaw, RW> { unsafe { Reg::new(self.address + 0x2e0) } }
    pub const fn l2_cache_acs_cnt_int_st(self) -> Reg<L2CacheAcsCntIntSt, R> { unsafe { Reg::new(self.address + 0x2e4) } }
    pub const fn l2_cache_acs_fail_ctrl(self) -> Reg<L2CacheAcsFailCtrl, RW> { unsafe { Reg::new(self.address + 0x2e8) } }
    pub const fn l2_cache_acs_fail_int_ena(self) -> Reg<L2CacheAcsFailIntEna, RW> { unsafe { Reg::new(self.address + 0x2ec) } }
    pub const fn l2_cache_acs_fail_int_clr(self) -> Reg<L2CacheAcsFailIntClr, W> { unsafe { Reg::new(self.address + 0x2f0) } }
    pub const fn l2_cache_acs_fail_int_raw(self) -> Reg<L2CacheAcsFailIntRaw, RW> { unsafe { Reg::new(self.address + 0x2f4) } }
    pub const fn l2_cache_acs_fail_int_st(self) -> Reg<L2CacheAcsFailIntSt, R> { unsafe { Reg::new(self.address + 0x2f8) } }
    pub const fn l2_cache_acs_cnt_ctrl(self) -> Reg<L2CacheAcsCntCtrl, RW> { unsafe { Reg::new(self.address + 0x2fc) } }
    pub const fn l2_ibus_acs_hit_cnt(self, n: usize) -> Reg<L2IbusAcsHitCnt, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x300 + n * 0x10) } }
    pub const fn l2_ibus_acs_miss_cnt(self, n: usize) -> Reg<L2IbusAcsMissCnt, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x304 + n * 0x10) } }
    pub const fn l2_ibus_acs_conflict_cnt(self, n: usize) -> Reg<L2IbusAcsConflictCnt, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x308 + n * 0x10) } }
    pub const fn l2_ibus_acs_nxtlvl_rd_cnt(self, n: usize) -> Reg<L2IbusAcsNxtlvlRdCnt, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x30c + n * 0x10) } }
    pub const fn l2_dbus_acs_hit_cnt(self, n: usize) -> Reg<L2DbusAcsHitCnt, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x340 + n * 0x14) } }
    pub const fn l2_dbus_acs_miss_cnt(self, n: usize) -> Reg<L2DbusAcsMissCnt, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x344 + n * 0x14) } }
    pub const fn l2_dbus_acs_conflict_cnt(self, n: usize) -> Reg<L2DbusAcsConflictCnt, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x348 + n * 0x14) } }
    pub const fn l2_dbus_acs_nxtlvl_rd_cnt(self, n: usize) -> Reg<L2DbusAcsNxtlvlRdCnt, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x34c + n * 0x14) } }
    pub const fn l2_dbus_acs_nxtlvl_wr_cnt(self, n: usize) -> Reg<L2DbusAcsNxtlvlWrCnt, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x350 + n * 0x14) } }
    pub const fn l2_cache_acs_fail_id_attr(self) -> Reg<L2CacheAcsFailIdAttr, R> { unsafe { Reg::new(self.address + 0x390) } }
    pub const fn l2_cache_acs_fail_addr(self) -> Reg<L2CacheAcsFailAddr, R> { unsafe { Reg::new(self.address + 0x394) } }
    pub const fn l2_cache_sync_preload_int_ena(self) -> Reg<L2CacheSyncPreloadIntEna, RW> { unsafe { Reg::new(self.address + 0x398) } }
    pub const fn l2_cache_sync_preload_int_clr(self) -> Reg<L2CacheSyncPreloadIntClr, W> { unsafe { Reg::new(self.address + 0x39c) } }
    pub const fn l2_cache_sync_preload_int_raw(self) -> Reg<L2CacheSyncPreloadIntRaw, RW> { unsafe { Reg::new(self.address + 0x3a0) } }
    pub const fn l2_cache_sync_preload_int_st(self) -> Reg<L2CacheSyncPreloadIntSt, R> { unsafe { Reg::new(self.address + 0x3a4) } }
    pub const fn l2_cache_sync_preload_exception(self) -> Reg<L2CacheSyncPreloadException, R> { unsafe { Reg::new(self.address + 0x3a8) } }
    pub const fn l2_cache_sync_rst_ctrl(self) -> Reg<L2CacheSyncRstCtrl, RW> { unsafe { Reg::new(self.address + 0x3ac) } }
    pub const fn l2_cache_preload_rst_ctrl(self) -> Reg<L2CachePreloadRstCtrl, RW> { unsafe { Reg::new(self.address + 0x3b0) } }
    pub const fn l2_cache_autoload_buf_clr_ctrl(self) -> Reg<L2CacheAutoloadBufClrCtrl, RW> { unsafe { Reg::new(self.address + 0x3b4) } }
    pub const fn l2_unallocate_buffer_clear(self) -> Reg<L2UnallocateBufferClear, RW> { unsafe { Reg::new(self.address + 0x3b8) } }
    pub const fn l2_cache_access_attr_ctrl(self) -> Reg<L2CacheAccessAttrCtrl, RW> { unsafe { Reg::new(self.address + 0x3bc) } }
    pub const fn l2_cache_object_ctrl(self) -> Reg<L2CacheObjectCtrl, RW> { unsafe { Reg::new(self.address + 0x3c0) } }
    pub const fn clock_gate(self) -> Reg<ClockGate, RW> { unsafe { Reg::new(self.address + 0x3d4) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1IcacheCtrl(pub u32);

impl L1IcacheCtrl {
    pub const fn l1_icache_shut_ibus0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache_shut_ibus0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache_shut_ibus1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_icache_shut_ibus1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache_shut_ibus2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_icache_shut_ibus3(self) -> bool { get(self.0, 3, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DcacheCtrl(pub u32);

impl L1DcacheCtrl {
    pub const fn l1_dcache_shut_dbus0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_dcache_shut_dbus0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_dcache_shut_dbus1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_dcache_shut_dbus1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_dcache_shut_dbus2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_dcache_shut_dbus3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn l1_dcache_shut_dma(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_dcache_shut_dma(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1BypassCacheConf(pub u32);

impl L1BypassCacheConf {
    pub const fn bypass_l1_icache0_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_bypass_l1_icache0_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn bypass_l1_icache1_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_bypass_l1_icache1_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn bypass_l1_icache2_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn bypass_l1_icache3_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn bypass_l1_dcache_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_bypass_l1_dcache_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAtomicConf(pub u32);

impl L1CacheAtomicConf {
    pub const fn l1_dcache_atomic_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_dcache_atomic_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1IcacheCachesizeConf(pub u32);

impl L1IcacheCachesizeConf {
    pub const fn l1_icache_cachesize_256(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn l1_icache_cachesize_512(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_icache_cachesize_1k(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_icache_cachesize_2k(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn l1_icache_cachesize_4k(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn l1_icache_cachesize_8k(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn l1_icache_cachesize_16k(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn l1_icache_cachesize_32k(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn l1_icache_cachesize_64k(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn l1_icache_cachesize_128k(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn l1_icache_cachesize_256k(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn l1_icache_cachesize_512k(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn l1_icache_cachesize_1024k(self) -> bool { get(self.0, 12, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1IcacheBlocksizeConf(pub u32);

impl L1IcacheBlocksizeConf {
    pub const fn l1_icache_blocksize_8(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn l1_icache_blocksize_16(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_icache_blocksize_32(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_icache_blocksize_64(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn l1_icache_blocksize_128(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn l1_icache_blocksize_256(self) -> bool { get(self.0, 5, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DcacheCachesizeConf(pub u32);

impl L1DcacheCachesizeConf {
    pub const fn l1_dcache_cachesize_256(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn l1_dcache_cachesize_512(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_dcache_cachesize_1k(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_dcache_cachesize_2k(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn l1_dcache_cachesize_4k(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn l1_dcache_cachesize_8k(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn l1_dcache_cachesize_16k(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn l1_dcache_cachesize_32k(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn l1_dcache_cachesize_64k(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn l1_dcache_cachesize_128k(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn l1_dcache_cachesize_256k(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn l1_dcache_cachesize_512k(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn l1_dcache_cachesize_1024k(self) -> bool { get(self.0, 12, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DcacheBlocksizeConf(pub u32);

impl L1DcacheBlocksizeConf {
    pub const fn l1_dcache_blocksize_8(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn l1_dcache_blocksize_16(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_dcache_blocksize_32(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_dcache_blocksize_64(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn l1_dcache_blocksize_128(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn l1_dcache_blocksize_256(self) -> bool { get(self.0, 5, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheWrapAroundCtrl(pub u32);

impl L1CacheWrapAroundCtrl {
    pub const fn l1_icache0_wrap(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache0_wrap(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache1_wrap(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_icache1_wrap(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache2_wrap(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_icache3_wrap(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn l1_dcache_wrap(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_dcache_wrap(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheTagMemPowerCtrl(pub u32);

impl L1CacheTagMemPowerCtrl {
    pub const fn l1_icache0_tag_mem_force_on(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache0_tag_mem_force_on(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache0_tag_mem_force_pd(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_icache0_tag_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache0_tag_mem_force_pu(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_l1_icache0_tag_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn l1_icache1_tag_mem_force_on(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_icache1_tag_mem_force_on(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn l1_icache1_tag_mem_force_pd(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l1_icache1_tag_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn l1_icache1_tag_mem_force_pu(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_l1_icache1_tag_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn l1_icache2_tag_mem_force_on(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn l1_icache2_tag_mem_force_pd(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn l1_icache2_tag_mem_force_pu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn l1_icache3_tag_mem_force_on(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn l1_icache3_tag_mem_force_pd(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn l1_icache3_tag_mem_force_pu(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn l1_dcache_tag_mem_force_on(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_l1_dcache_tag_mem_force_on(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn l1_dcache_tag_mem_force_pd(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_l1_dcache_tag_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn l1_dcache_tag_mem_force_pu(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_l1_dcache_tag_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheDataMemPowerCtrl(pub u32);

impl L1CacheDataMemPowerCtrl {
    pub const fn l1_icache0_data_mem_force_on(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache0_data_mem_force_on(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache0_data_mem_force_pd(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_icache0_data_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache0_data_mem_force_pu(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_l1_icache0_data_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn l1_icache1_data_mem_force_on(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_icache1_data_mem_force_on(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn l1_icache1_data_mem_force_pd(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l1_icache1_data_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn l1_icache1_data_mem_force_pu(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_l1_icache1_data_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn l1_icache2_data_mem_force_on(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn l1_icache2_data_mem_force_pd(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn l1_icache2_data_mem_force_pu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn l1_icache3_data_mem_force_on(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn l1_icache3_data_mem_force_pd(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn l1_icache3_data_mem_force_pu(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn l1_dcache_data_mem_force_on(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_l1_dcache_data_mem_force_on(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn l1_dcache_data_mem_force_pd(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_l1_dcache_data_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn l1_dcache_data_mem_force_pu(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_l1_dcache_data_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheFreezeCtrl(pub u32);

impl L1CacheFreezeCtrl {
    pub const fn l1_icache0_freeze_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache0_freeze_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache0_freeze_mode(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_icache0_freeze_mode(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache0_freeze_done(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_icache1_freeze_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_icache1_freeze_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn l1_icache1_freeze_mode(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l1_icache1_freeze_mode(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn l1_icache1_freeze_done(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn l1_icache2_freeze_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn l1_icache2_freeze_mode(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn l1_icache2_freeze_done(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn l1_icache3_freeze_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn l1_icache3_freeze_mode(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn l1_icache3_freeze_done(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn l1_dcache_freeze_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_l1_dcache_freeze_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn l1_dcache_freeze_mode(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_l1_dcache_freeze_mode(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn l1_dcache_freeze_done(self) -> bool { get(self.0, 18, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheDataMemAcsConf(pub u32);

impl L1CacheDataMemAcsConf {
    pub const fn l1_icache0_data_mem_rd_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache0_data_mem_rd_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache0_data_mem_wr_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_icache0_data_mem_wr_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache1_data_mem_rd_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_icache1_data_mem_rd_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn l1_icache1_data_mem_wr_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l1_icache1_data_mem_wr_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn l1_icache2_data_mem_rd_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn l1_icache2_data_mem_wr_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn l1_icache3_data_mem_rd_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn l1_icache3_data_mem_wr_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn l1_dcache_data_mem_rd_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_l1_dcache_data_mem_rd_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn l1_dcache_data_mem_wr_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_l1_dcache_data_mem_wr_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheTagMemAcsConf(pub u32);

impl L1CacheTagMemAcsConf {
    pub const fn l1_icache0_tag_mem_rd_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache0_tag_mem_rd_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache0_tag_mem_wr_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_icache0_tag_mem_wr_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache1_tag_mem_rd_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_icache1_tag_mem_rd_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn l1_icache1_tag_mem_wr_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l1_icache1_tag_mem_wr_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn l1_icache2_tag_mem_rd_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn l1_icache2_tag_mem_wr_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn l1_icache3_tag_mem_rd_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn l1_icache3_tag_mem_wr_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn l1_dcache_tag_mem_rd_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_l1_dcache_tag_mem_rd_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn l1_dcache_tag_mem_wr_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_l1_dcache_tag_mem_wr_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache0PrelockConf(pub u32);

impl L1Icache0PrelockConf {
    pub const fn l1_icache0_prelock_sct0_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache0_prelock_sct0_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache0_prelock_sct1_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_icache0_prelock_sct1_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache0_prelock_rgid(self) -> u32 { get(self.0, 2, 4) }
    pub const fn set_l1_icache0_prelock_rgid(&mut self, value: u32) { set(&mut self.0, 2, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache0PrelockSctAddr(pub u32);

impl L1Icache0PrelockSctAddr {
    pub const fn l1_icache0_prelock_sct_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l1_icache0_prelock_sct_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache0PrelockSctSize(pub u32);

impl L1Icache0PrelockSctSize {
    pub const fn l1_icache0_prelock_sct0_size(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_l1_icache0_prelock_sct0_size(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
    pub const fn l1_icache0_prelock_sct1_size(self) -> u32 { get(self.0, 16, 14) }
    pub const fn set_l1_icache0_prelock_sct1_size(&mut self, value: u32) { set(&mut self.0, 16, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache1PrelockConf(pub u32);

impl L1Icache1PrelockConf {
    pub const fn l1_icache1_prelock_sct0_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache1_prelock_sct0_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache1_prelock_sct1_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_icache1_prelock_sct1_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache1_prelock_rgid(self) -> u32 { get(self.0, 2, 4) }
    pub const fn set_l1_icache1_prelock_rgid(&mut self, value: u32) { set(&mut self.0, 2, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache1PrelockSctAddr(pub u32);

impl L1Icache1PrelockSctAddr {
    pub const fn l1_icache1_prelock_sct_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l1_icache1_prelock_sct_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache1PrelockSctSize(pub u32);

impl L1Icache1PrelockSctSize {
    pub const fn l1_icache1_prelock_sct0_size(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_l1_icache1_prelock_sct0_size(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
    pub const fn l1_icache1_prelock_sct1_size(self) -> u32 { get(self.0, 16, 14) }
    pub const fn set_l1_icache1_prelock_sct1_size(&mut self, value: u32) { set(&mut self.0, 16, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache2PrelockConf(pub u32);

impl L1Icache2PrelockConf {
    pub const fn l1_icache2_prelock_sct0_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn l1_icache2_prelock_sct1_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_icache2_prelock_rgid(self) -> u32 { get(self.0, 2, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache2PrelockSctAddr(pub u32);

impl L1Icache2PrelockSctAddr {
    pub const fn l1_icache2_prelock_sct_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache2PrelockSctSize(pub u32);

impl L1Icache2PrelockSctSize {
    pub const fn l1_icache2_prelock_sct0_size(self) -> u32 { get(self.0, 0, 14) }
    pub const fn l1_icache2_prelock_sct1_size(self) -> u32 { get(self.0, 16, 14) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache3PrelockConf(pub u32);

impl L1Icache3PrelockConf {
    pub const fn l1_icache3_prelock_sct0_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn l1_icache3_prelock_sct1_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_icache3_prelock_rgid(self) -> u32 { get(self.0, 2, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache3PrelockSctAddr(pub u32);

impl L1Icache3PrelockSctAddr {
    pub const fn l1_icache3_prelock_sct_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache3PrelockSctSize(pub u32);

impl L1Icache3PrelockSctSize {
    pub const fn l1_icache3_prelock_sct0_size(self) -> u32 { get(self.0, 0, 14) }
    pub const fn l1_icache3_prelock_sct1_size(self) -> u32 { get(self.0, 16, 14) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DcachePrelockConf(pub u32);

impl L1DcachePrelockConf {
    pub const fn l1_dcache_prelock_sct0_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_dcache_prelock_sct0_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_dcache_prelock_sct1_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_dcache_prelock_sct1_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_dcache_prelock_rgid(self) -> u32 { get(self.0, 2, 4) }
    pub const fn set_l1_dcache_prelock_rgid(&mut self, value: u32) { set(&mut self.0, 2, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DcachePrelockSctAddr(pub u32);

impl L1DcachePrelockSctAddr {
    pub const fn l1_dcache_prelock_sct_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l1_dcache_prelock_sct_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DcachePrelockSctSize(pub u32);

impl L1DcachePrelockSctSize {
    pub const fn l1_dcache_prelock_sct0_size(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_l1_dcache_prelock_sct0_size(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
    pub const fn l1_dcache_prelock_sct1_size(self) -> u32 { get(self.0, 16, 14) }
    pub const fn set_l1_dcache_prelock_sct1_size(&mut self, value: u32) { set(&mut self.0, 16, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LockCtrl(pub u32);

impl LockCtrl {
    pub const fn lock_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lock_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn unlock_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_unlock_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn lock_done(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn lock_rgid(self) -> u32 { get(self.0, 3, 4) }
    pub const fn set_lock_rgid(&mut self, value: u32) { set(&mut self.0, 3, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LockMap(pub u32);

impl LockMap {
    pub const fn lock_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lock_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LockAddr(pub u32);

impl LockAddr {
    pub const fn lock_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_lock_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LockSize(pub u32);

impl LockSize {
    pub const fn lock_size(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_lock_size(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SyncCtrl(pub u32);

impl SyncCtrl {
    pub const fn invalidate_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_invalidate_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn clean_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_clean_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn writeback_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_writeback_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn writeback_invalidate_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_writeback_invalidate_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn sync_done(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn sync_rgid(self) -> u32 { get(self.0, 5, 4) }
    pub const fn set_sync_rgid(&mut self, value: u32) { set(&mut self.0, 5, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SyncMap(pub u32);

impl SyncMap {
    pub const fn sync_map(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_sync_map(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SyncAddr(pub u32);

impl SyncAddr {
    pub const fn sync_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_sync_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SyncSize(pub u32);

impl SyncSize {
    pub const fn sync_size(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_sync_size(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache0PreloadCtrl(pub u32);

impl L1Icache0PreloadCtrl {
    pub const fn l1_icache0_preload_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache0_preload_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache0_preload_done(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_icache0_preload_order(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_l1_icache0_preload_order(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn l1_icache0_preload_rgid(self) -> u32 { get(self.0, 3, 4) }
    pub const fn set_l1_icache0_preload_rgid(&mut self, value: u32) { set(&mut self.0, 3, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache0PreloadAddr(pub u32);

impl L1Icache0PreloadAddr {
    pub const fn l1_icache0_preload_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l1_icache0_preload_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache0PreloadSize(pub u32);

impl L1Icache0PreloadSize {
    pub const fn l1_icache0_preload_size(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_l1_icache0_preload_size(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache1PreloadCtrl(pub u32);

impl L1Icache1PreloadCtrl {
    pub const fn l1_icache1_preload_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache1_preload_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache1_preload_done(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_icache1_preload_order(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_l1_icache1_preload_order(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn l1_icache1_preload_rgid(self) -> u32 { get(self.0, 3, 4) }
    pub const fn set_l1_icache1_preload_rgid(&mut self, value: u32) { set(&mut self.0, 3, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache1PreloadAddr(pub u32);

impl L1Icache1PreloadAddr {
    pub const fn l1_icache1_preload_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l1_icache1_preload_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache1PreloadSize(pub u32);

impl L1Icache1PreloadSize {
    pub const fn l1_icache1_preload_size(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_l1_icache1_preload_size(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache2PreloadCtrl(pub u32);

impl L1Icache2PreloadCtrl {
    pub const fn l1_icache2_preload_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn l1_icache2_preload_done(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_icache2_preload_order(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_icache2_preload_rgid(self) -> u32 { get(self.0, 3, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache2PreloadAddr(pub u32);

impl L1Icache2PreloadAddr {
    pub const fn l1_icache2_preload_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache2PreloadSize(pub u32);

impl L1Icache2PreloadSize {
    pub const fn l1_icache2_preload_size(self) -> u32 { get(self.0, 0, 14) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache3PreloadCtrl(pub u32);

impl L1Icache3PreloadCtrl {
    pub const fn l1_icache3_preload_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn l1_icache3_preload_done(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_icache3_preload_order(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_icache3_preload_rgid(self) -> u32 { get(self.0, 3, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache3PreloadAddr(pub u32);

impl L1Icache3PreloadAddr {
    pub const fn l1_icache3_preload_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache3PreloadSize(pub u32);

impl L1Icache3PreloadSize {
    pub const fn l1_icache3_preload_size(self) -> u32 { get(self.0, 0, 14) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DcachePreloadCtrl(pub u32);

impl L1DcachePreloadCtrl {
    pub const fn l1_dcache_preload_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_dcache_preload_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_dcache_preload_done(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_dcache_preload_order(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_l1_dcache_preload_order(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn l1_dcache_preload_rgid(self) -> u32 { get(self.0, 3, 4) }
    pub const fn set_l1_dcache_preload_rgid(&mut self, value: u32) { set(&mut self.0, 3, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DcachePreloadAddr(pub u32);

impl L1DcachePreloadAddr {
    pub const fn l1_dcache_preload_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l1_dcache_preload_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DcachePreloadSize(pub u32);

impl L1DcachePreloadSize {
    pub const fn l1_dcache_preload_size(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_l1_dcache_preload_size(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache0AutoloadCtrl(pub u32);

impl L1Icache0AutoloadCtrl {
    pub const fn l1_icache0_autoload_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache0_autoload_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache0_autoload_done(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_icache0_autoload_order(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_l1_icache0_autoload_order(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn l1_icache0_autoload_trigger_mode(self) -> u32 { get(self.0, 3, 2) }
    pub const fn set_l1_icache0_autoload_trigger_mode(&mut self, value: u32) { set(&mut self.0, 3, 2, value) }
    pub const fn l1_icache0_autoload_sct0_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_l1_icache0_autoload_sct0_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn l1_icache0_autoload_sct1_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_l1_icache0_autoload_sct1_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn l1_icache0_autoload_rgid(self) -> u32 { get(self.0, 10, 4) }
    pub const fn set_l1_icache0_autoload_rgid(&mut self, value: u32) { set(&mut self.0, 10, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache0AutoloadSctAddr(pub u32);

impl L1Icache0AutoloadSctAddr {
    pub const fn l1_icache0_autoload_sct_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l1_icache0_autoload_sct_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache0AutoloadSctSize(pub u32);

impl L1Icache0AutoloadSctSize {
    pub const fn l1_icache0_autoload_sct_size(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_l1_icache0_autoload_sct_size(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache1AutoloadCtrl(pub u32);

impl L1Icache1AutoloadCtrl {
    pub const fn l1_icache1_autoload_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache1_autoload_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache1_autoload_done(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_icache1_autoload_order(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_l1_icache1_autoload_order(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn l1_icache1_autoload_trigger_mode(self) -> u32 { get(self.0, 3, 2) }
    pub const fn set_l1_icache1_autoload_trigger_mode(&mut self, value: u32) { set(&mut self.0, 3, 2, value) }
    pub const fn l1_icache1_autoload_sct0_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_l1_icache1_autoload_sct0_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn l1_icache1_autoload_sct1_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_l1_icache1_autoload_sct1_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn l1_icache1_autoload_rgid(self) -> u32 { get(self.0, 10, 4) }
    pub const fn set_l1_icache1_autoload_rgid(&mut self, value: u32) { set(&mut self.0, 10, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache1AutoloadSctAddr(pub u32);

impl L1Icache1AutoloadSctAddr {
    pub const fn l1_icache1_autoload_sct_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l1_icache1_autoload_sct_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache1AutoloadSctSize(pub u32);

impl L1Icache1AutoloadSctSize {
    pub const fn l1_icache1_autoload_sct_size(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_l1_icache1_autoload_sct_size(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache2AutoloadCtrl(pub u32);

impl L1Icache2AutoloadCtrl {
    pub const fn l1_icache2_autoload_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn l1_icache2_autoload_done(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_icache2_autoload_order(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_icache2_autoload_trigger_mode(self) -> u32 { get(self.0, 3, 2) }
    pub const fn l1_icache2_autoload_sct0_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn l1_icache2_autoload_sct1_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn l1_icache2_autoload_rgid(self) -> u32 { get(self.0, 10, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache2AutoloadSctAddr(pub u32);

impl L1Icache2AutoloadSctAddr {
    pub const fn l1_icache2_autoload_sct_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache2AutoloadSctSize(pub u32);

impl L1Icache2AutoloadSctSize {
    pub const fn l1_icache2_autoload_sct_size(self) -> u32 { get(self.0, 0, 28) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache3AutoloadCtrl(pub u32);

impl L1Icache3AutoloadCtrl {
    pub const fn l1_icache3_autoload_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn l1_icache3_autoload_done(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_icache3_autoload_order(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_icache3_autoload_trigger_mode(self) -> u32 { get(self.0, 3, 2) }
    pub const fn l1_icache3_autoload_sct0_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn l1_icache3_autoload_sct1_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn l1_icache3_autoload_rgid(self) -> u32 { get(self.0, 10, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache3AutoloadSctAddr(pub u32);

impl L1Icache3AutoloadSctAddr {
    pub const fn l1_icache3_autoload_sct_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1Icache3AutoloadSctSize(pub u32);

impl L1Icache3AutoloadSctSize {
    pub const fn l1_icache3_autoload_sct_size(self) -> u32 { get(self.0, 0, 28) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DcacheAutoloadCtrl(pub u32);

impl L1DcacheAutoloadCtrl {
    pub const fn l1_dcache_autoload_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_dcache_autoload_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_dcache_autoload_done(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_dcache_autoload_order(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_l1_dcache_autoload_order(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn l1_dcache_autoload_trigger_mode(self) -> u32 { get(self.0, 3, 2) }
    pub const fn set_l1_dcache_autoload_trigger_mode(&mut self, value: u32) { set(&mut self.0, 3, 2, value) }
    pub const fn l1_dcache_autoload_sct0_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_l1_dcache_autoload_sct0_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn l1_dcache_autoload_sct1_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_l1_dcache_autoload_sct1_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn l1_dcache_autoload_sct2_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_l1_dcache_autoload_sct2_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn l1_dcache_autoload_sct3_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_l1_dcache_autoload_sct3_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn l1_dcache_autoload_rgid(self) -> u32 { get(self.0, 12, 4) }
    pub const fn set_l1_dcache_autoload_rgid(&mut self, value: u32) { set(&mut self.0, 12, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DcacheAutoloadSctAddr(pub u32);

impl L1DcacheAutoloadSctAddr {
    pub const fn l1_dcache_autoload_sct_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l1_dcache_autoload_sct_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DcacheAutoloadSctSize(pub u32);

impl L1DcacheAutoloadSctSize {
    pub const fn l1_dcache_autoload_sct_size(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_l1_dcache_autoload_sct_size(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsCntIntEna(pub u32);

impl L1CacheAcsCntIntEna {
    pub const fn l1_ibus0_ovf_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_ibus0_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_ibus1_ovf_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_ibus1_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_ibus2_ovf_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_ibus3_ovf_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn l1_dbus0_ovf_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_dbus0_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn l1_dbus1_ovf_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l1_dbus1_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn l1_dbus2_ovf_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn l1_dbus3_ovf_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsCntIntClr(pub u32);

impl L1CacheAcsCntIntClr {
    pub const fn set_l1_ibus0_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_l1_ibus1_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_ibus2_ovf_int_clr(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_ibus3_ovf_int_clr(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_l1_dbus0_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_l1_dbus1_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn l1_dbus2_ovf_int_clr(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn l1_dbus3_ovf_int_clr(self) -> bool { get(self.0, 7, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsCntIntRaw(pub u32);

impl L1CacheAcsCntIntRaw {
    pub const fn l1_ibus0_ovf_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_ibus0_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_ibus1_ovf_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_ibus1_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_ibus2_ovf_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_l1_ibus2_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn l1_ibus3_ovf_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_l1_ibus3_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn l1_dbus0_ovf_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_dbus0_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn l1_dbus1_ovf_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l1_dbus1_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn l1_dbus2_ovf_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_l1_dbus2_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn l1_dbus3_ovf_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_l1_dbus3_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsCntIntSt(pub u32);

impl L1CacheAcsCntIntSt {
    pub const fn l1_ibus0_ovf_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn l1_ibus1_ovf_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_ibus2_ovf_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_ibus3_ovf_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn l1_dbus0_ovf_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn l1_dbus1_ovf_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn l1_dbus2_ovf_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn l1_dbus3_ovf_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsFailCtrl(pub u32);

impl L1CacheAcsFailCtrl {
    pub const fn l1_icache0_acs_fail_check_mode(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache0_acs_fail_check_mode(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache1_acs_fail_check_mode(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_icache1_acs_fail_check_mode(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache2_acs_fail_check_mode(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_l1_icache2_acs_fail_check_mode(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn l1_icache3_acs_fail_check_mode(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_l1_icache3_acs_fail_check_mode(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn l1_dcache_acs_fail_check_mode(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_dcache_acs_fail_check_mode(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsFailIntEna(pub u32);

impl L1CacheAcsFailIntEna {
    pub const fn l1_icache0_fail_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache0_fail_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache1_fail_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_icache1_fail_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache2_fail_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_icache3_fail_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn l1_dcache_fail_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_dcache_fail_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsFailIntClr(pub u32);

impl L1CacheAcsFailIntClr {
    pub const fn set_l1_icache0_fail_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_l1_icache1_fail_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache2_fail_int_clr(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_icache3_fail_int_clr(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_l1_dcache_fail_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsFailIntRaw(pub u32);

impl L1CacheAcsFailIntRaw {
    pub const fn l1_icache0_fail_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache0_fail_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache1_fail_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_icache1_fail_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache2_fail_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_l1_icache2_fail_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn l1_icache3_fail_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_l1_icache3_fail_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn l1_dcache_fail_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_dcache_fail_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsFailIntSt(pub u32);

impl L1CacheAcsFailIntSt {
    pub const fn l1_icache0_fail_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn l1_icache1_fail_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_icache2_fail_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_icache3_fail_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn l1_dcache_fail_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAcsCntCtrl(pub u32);

impl L1CacheAcsCntCtrl {
    pub const fn l1_ibus0_cnt_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_ibus0_cnt_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_ibus1_cnt_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_ibus1_cnt_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_ibus2_cnt_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_ibus3_cnt_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn l1_dbus0_cnt_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_dbus0_cnt_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn l1_dbus1_cnt_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l1_dbus1_cnt_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn l1_dbus2_cnt_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn l1_dbus3_cnt_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_l1_ibus0_cnt_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_l1_ibus1_cnt_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn l1_ibus2_cnt_clr(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn l1_ibus3_cnt_clr(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_l1_dbus0_cnt_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_l1_dbus1_cnt_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn l1_dbus2_cnt_clr(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn l1_dbus3_cnt_clr(self) -> bool { get(self.0, 23, 1) != 0 }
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
pub struct L1IbusAcsNxtlvlRdCnt(pub u32);

impl L1IbusAcsNxtlvlRdCnt {
    pub const fn l1_ibus_nxtlvl_rd_cnt(self) -> u32 { get(self.0, 0, 32) }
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
pub struct L1DbusAcsNxtlvlRdCnt(pub u32);

impl L1DbusAcsNxtlvlRdCnt {
    pub const fn l1_dbus_nxtlvl_rd_cnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DbusAcsNxtlvlWrCnt(pub u32);

impl L1DbusAcsNxtlvlWrCnt {
    pub const fn l1_dbus_nxtlvl_wr_cnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1IcacheAcsFailIdAttr(pub u32);

impl L1IcacheAcsFailIdAttr {
    pub const fn l1_icache_fail_id(self) -> u32 { get(self.0, 0, 16) }
    pub const fn l1_icache_fail_attr(self) -> u32 { get(self.0, 16, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1IcacheAcsFailAddr(pub u32);

impl L1IcacheAcsFailAddr {
    pub const fn l1_icache_fail_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DcacheAcsFailIdAttr(pub u32);

impl L1DcacheAcsFailIdAttr {
    pub const fn l1_dcache_fail_id(self) -> u32 { get(self.0, 0, 16) }
    pub const fn l1_dcache_fail_attr(self) -> u32 { get(self.0, 16, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1DcacheAcsFailAddr(pub u32);

impl L1DcacheAcsFailAddr {
    pub const fn l1_dcache_fail_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SyncL1CachePreloadIntEna(pub u32);

impl SyncL1CachePreloadIntEna {
    pub const fn l1_icache0_pld_done_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache0_pld_done_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache1_pld_done_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_icache1_pld_done_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache2_pld_done_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_icache3_pld_done_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn l1_dcache_pld_done_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_dcache_pld_done_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn sync_done_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_sync_done_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn l1_icache0_pld_err_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_l1_icache0_pld_err_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn l1_icache1_pld_err_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_l1_icache1_pld_err_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn l1_icache2_pld_err_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn l1_icache3_pld_err_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn l1_dcache_pld_err_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_l1_dcache_pld_err_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn sync_err_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_sync_err_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SyncL1CachePreloadIntClr(pub u32);

impl SyncL1CachePreloadIntClr {
    pub const fn set_l1_icache0_pld_done_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_l1_icache1_pld_done_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache2_pld_done_int_clr(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_icache3_pld_done_int_clr(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_l1_dcache_pld_done_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_sync_done_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_l1_icache0_pld_err_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_l1_icache1_pld_err_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn l1_icache2_pld_err_int_clr(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn l1_icache3_pld_err_int_clr(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_l1_dcache_pld_err_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_sync_err_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SyncL1CachePreloadIntRaw(pub u32);

impl SyncL1CachePreloadIntRaw {
    pub const fn l1_icache0_pld_done_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache0_pld_done_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache1_pld_done_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_icache1_pld_done_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache2_pld_done_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_l1_icache2_pld_done_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn l1_icache3_pld_done_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_l1_icache3_pld_done_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn l1_dcache_pld_done_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_dcache_pld_done_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn sync_done_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_sync_done_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn l1_icache0_pld_err_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_l1_icache0_pld_err_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn l1_icache1_pld_err_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_l1_icache1_pld_err_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn l1_icache2_pld_err_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_l1_icache2_pld_err_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn l1_icache3_pld_err_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_l1_icache3_pld_err_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn l1_dcache_pld_err_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_l1_dcache_pld_err_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn sync_err_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_sync_err_int_raw(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SyncL1CachePreloadIntSt(pub u32);

impl SyncL1CachePreloadIntSt {
    pub const fn l1_icache0_pld_done_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn l1_icache1_pld_done_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l1_icache2_pld_done_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_icache3_pld_done_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn l1_dcache_pld_done_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn sync_done_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn l1_icache0_pld_err_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn l1_icache1_pld_err_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn l1_icache2_pld_err_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn l1_icache3_pld_err_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn l1_dcache_pld_err_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn sync_err_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SyncL1CachePreloadException(pub u32);

impl SyncL1CachePreloadException {
    pub const fn l1_icache0_pld_err_code(self) -> u32 { get(self.0, 0, 2) }
    pub const fn l1_icache1_pld_err_code(self) -> u32 { get(self.0, 2, 2) }
    pub const fn l1_icache2_pld_err_code(self) -> u32 { get(self.0, 4, 2) }
    pub const fn l1_icache3_pld_err_code(self) -> u32 { get(self.0, 6, 2) }
    pub const fn l1_dcache_pld_err_code(self) -> u32 { get(self.0, 8, 2) }
    pub const fn sync_err_code(self) -> u32 { get(self.0, 12, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheSyncRstCtrl(pub u32);

impl L1CacheSyncRstCtrl {
    pub const fn l1_icache0_sync_rst(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache0_sync_rst(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache1_sync_rst(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_icache1_sync_rst(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache2_sync_rst(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_icache3_sync_rst(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn l1_dcache_sync_rst(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_dcache_sync_rst(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CachePreloadRstCtrl(pub u32);

impl L1CachePreloadRstCtrl {
    pub const fn l1_icache0_pld_rst(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache0_pld_rst(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache1_pld_rst(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_icache1_pld_rst(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache2_pld_rst(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_icache3_pld_rst(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn l1_dcache_pld_rst(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_dcache_pld_rst(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheAutoloadBufClrCtrl(pub u32);

impl L1CacheAutoloadBufClrCtrl {
    pub const fn l1_icache0_ald_buf_clr(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache0_ald_buf_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache1_ald_buf_clr(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_icache1_ald_buf_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache2_ald_buf_clr(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_icache3_ald_buf_clr(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn l1_dcache_ald_buf_clr(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_dcache_ald_buf_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1UnallocateBufferClear(pub u32);

impl L1UnallocateBufferClear {
    pub const fn l1_icache0_unalloc_clr(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache0_unalloc_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache1_unalloc_clr(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_icache1_unalloc_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache2_unalloc_clr(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_icache3_unalloc_clr(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn l1_dcache_unalloc_clr(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_dcache_unalloc_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L1CacheObjectCtrl(pub u32);

impl L1CacheObjectCtrl {
    pub const fn l1_icache0_tag_object(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l1_icache0_tag_object(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l1_icache1_tag_object(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l1_icache1_tag_object(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l1_icache2_tag_object(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l1_icache3_tag_object(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn l1_dcache_tag_object(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l1_dcache_tag_object(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn l1_icache0_mem_object(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_l1_icache0_mem_object(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn l1_icache1_mem_object(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_l1_icache1_mem_object(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn l1_icache2_mem_object(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn l1_icache3_mem_object(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn l1_dcache_mem_object(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_l1_dcache_mem_object(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LCacheWayObject(pub u32);

impl LCacheWayObject {
    pub const fn l_cache_way_object(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_l_cache_way_object(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LCacheVaddr(pub u32);

impl LCacheVaddr {
    pub const fn l_cache_vaddr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l_cache_vaddr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LCacheDebugBus(pub u32);

impl LCacheDebugBus {
    pub const fn l_cache_debug_bus(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l_cache_debug_bus(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheCtrl(pub u32);

impl L2CacheCtrl {
    pub const fn l2_cache_shut_dma(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l2_cache_shut_dma(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2BypassCacheConf(pub u32);

impl L2BypassCacheConf {
    pub const fn bypass_l2_cache_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_bypass_l2_cache_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheCachesizeConf(pub u32);

impl L2CacheCachesizeConf {
    pub const fn l2_cache_cachesize_256(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn l2_cache_cachesize_512(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l2_cache_cachesize_1k(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l2_cache_cachesize_2k(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn l2_cache_cachesize_4k(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn l2_cache_cachesize_8k(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn l2_cache_cachesize_16k(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn l2_cache_cachesize_32k(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn l2_cache_cachesize_64k(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn l2_cache_cachesize_128k(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_l2_cache_cachesize_128k(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn l2_cache_cachesize_256k(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_l2_cache_cachesize_256k(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn l2_cache_cachesize_512k(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_l2_cache_cachesize_512k(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn l2_cache_cachesize_1024k(self) -> bool { get(self.0, 12, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheBlocksizeConf(pub u32);

impl L2CacheBlocksizeConf {
    pub const fn l2_cache_blocksize_8(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn l2_cache_blocksize_16(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l2_cache_blocksize_32(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn l2_cache_blocksize_64(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_l2_cache_blocksize_64(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn l2_cache_blocksize_128(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_l2_cache_blocksize_128(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn l2_cache_blocksize_256(self) -> bool { get(self.0, 5, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheWrapAroundCtrl(pub u32);

impl L2CacheWrapAroundCtrl {
    pub const fn l2_cache_wrap(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l2_cache_wrap(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheTagMemPowerCtrl(pub u32);

impl L2CacheTagMemPowerCtrl {
    pub const fn l2_cache_tag_mem_force_on(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_l2_cache_tag_mem_force_on(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn l2_cache_tag_mem_force_pd(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_l2_cache_tag_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn l2_cache_tag_mem_force_pu(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_l2_cache_tag_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheDataMemPowerCtrl(pub u32);

impl L2CacheDataMemPowerCtrl {
    pub const fn l2_cache_data_mem_force_on(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_l2_cache_data_mem_force_on(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn l2_cache_data_mem_force_pd(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_l2_cache_data_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn l2_cache_data_mem_force_pu(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_l2_cache_data_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheFreezeCtrl(pub u32);

impl L2CacheFreezeCtrl {
    pub const fn l2_cache_freeze_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_l2_cache_freeze_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn l2_cache_freeze_mode(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_l2_cache_freeze_mode(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn l2_cache_freeze_done(self) -> bool { get(self.0, 22, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheDataMemAcsConf(pub u32);

impl L2CacheDataMemAcsConf {
    pub const fn l2_cache_data_mem_rd_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_l2_cache_data_mem_rd_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn l2_cache_data_mem_wr_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_l2_cache_data_mem_wr_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheTagMemAcsConf(pub u32);

impl L2CacheTagMemAcsConf {
    pub const fn l2_cache_tag_mem_rd_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_l2_cache_tag_mem_rd_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn l2_cache_tag_mem_wr_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_l2_cache_tag_mem_wr_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CachePrelockConf(pub u32);

impl L2CachePrelockConf {
    pub const fn l2_cache_prelock_sct0_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l2_cache_prelock_sct0_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l2_cache_prelock_sct1_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l2_cache_prelock_sct1_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l2_cache_prelock_rgid(self) -> u32 { get(self.0, 2, 4) }
    pub const fn set_l2_cache_prelock_rgid(&mut self, value: u32) { set(&mut self.0, 2, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CachePrelockSctAddr(pub u32);

impl L2CachePrelockSctAddr {
    pub const fn l2_cache_prelock_sct_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l2_cache_prelock_sct_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CachePrelockSctSize(pub u32);

impl L2CachePrelockSctSize {
    pub const fn l2_cache_prelock_sct0_size(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_l2_cache_prelock_sct0_size(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn l2_cache_prelock_sct1_size(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_l2_cache_prelock_sct1_size(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CachePreloadCtrl(pub u32);

impl L2CachePreloadCtrl {
    pub const fn l2_cache_preload_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l2_cache_preload_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l2_cache_preload_done(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l2_cache_preload_order(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_l2_cache_preload_order(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn l2_cache_preload_rgid(self) -> u32 { get(self.0, 3, 4) }
    pub const fn set_l2_cache_preload_rgid(&mut self, value: u32) { set(&mut self.0, 3, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CachePreloadAddr(pub u32);

impl L2CachePreloadAddr {
    pub const fn l2_cache_preload_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l2_cache_preload_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CachePreloadSize(pub u32);

impl L2CachePreloadSize {
    pub const fn l2_cache_preload_size(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_l2_cache_preload_size(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheAutoloadCtrl(pub u32);

impl L2CacheAutoloadCtrl {
    pub const fn l2_cache_autoload_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l2_cache_autoload_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l2_cache_autoload_done(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn l2_cache_autoload_order(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_l2_cache_autoload_order(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn l2_cache_autoload_trigger_mode(self) -> u32 { get(self.0, 3, 2) }
    pub const fn set_l2_cache_autoload_trigger_mode(&mut self, value: u32) { set(&mut self.0, 3, 2, value) }
    pub const fn l2_cache_autoload_sct0_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_l2_cache_autoload_sct0_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn l2_cache_autoload_sct1_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_l2_cache_autoload_sct1_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn l2_cache_autoload_sct2_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_l2_cache_autoload_sct2_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn l2_cache_autoload_sct3_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_l2_cache_autoload_sct3_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn l2_cache_autoload_rgid(self) -> u32 { get(self.0, 12, 4) }
    pub const fn set_l2_cache_autoload_rgid(&mut self, value: u32) { set(&mut self.0, 12, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheAutoloadSctAddr(pub u32);

impl L2CacheAutoloadSctAddr {
    pub const fn l2_cache_autoload_sct_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l2_cache_autoload_sct_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheAutoloadSctSize(pub u32);

impl L2CacheAutoloadSctSize {
    pub const fn l2_cache_autoload_sct_size(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_l2_cache_autoload_sct_size(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheAcsCntIntEna(pub u32);

impl L2CacheAcsCntIntEna {
    pub const fn l2_ibus0_ovf_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_l2_ibus0_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn l2_ibus1_ovf_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_l2_ibus1_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn l2_ibus2_ovf_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn l2_ibus3_ovf_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn l2_dbus0_ovf_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_l2_dbus0_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn l2_dbus1_ovf_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_l2_dbus1_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn l2_dbus2_ovf_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn l2_dbus3_ovf_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheAcsCntIntClr(pub u32);

impl L2CacheAcsCntIntClr {
    pub const fn set_l2_ibus0_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_l2_ibus1_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn l2_ibus2_ovf_int_clr(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn l2_ibus3_ovf_int_clr(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_l2_dbus0_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_l2_dbus1_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn l2_dbus2_ovf_int_clr(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn l2_dbus3_ovf_int_clr(self) -> bool { get(self.0, 15, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheAcsCntIntRaw(pub u32);

impl L2CacheAcsCntIntRaw {
    pub const fn l2_ibus0_ovf_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_l2_ibus0_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn l2_ibus1_ovf_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_l2_ibus1_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn l2_ibus2_ovf_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_l2_ibus2_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn l2_ibus3_ovf_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_l2_ibus3_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn l2_dbus0_ovf_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_l2_dbus0_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn l2_dbus1_ovf_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_l2_dbus1_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn l2_dbus2_ovf_int_raw(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_l2_dbus2_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn l2_dbus3_ovf_int_raw(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_l2_dbus3_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheAcsCntIntSt(pub u32);

impl L2CacheAcsCntIntSt {
    pub const fn l2_ibus0_ovf_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn l2_ibus1_ovf_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn l2_ibus2_ovf_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn l2_ibus3_ovf_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn l2_dbus0_ovf_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn l2_dbus1_ovf_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn l2_dbus2_ovf_int_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn l2_dbus3_ovf_int_st(self) -> bool { get(self.0, 15, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheAcsFailCtrl(pub u32);

impl L2CacheAcsFailCtrl {
    pub const fn l2_cache_acs_fail_check_mode(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l2_cache_acs_fail_check_mode(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheAcsFailIntEna(pub u32);

impl L2CacheAcsFailIntEna {
    pub const fn l2_cache_fail_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l2_cache_fail_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheAcsFailIntClr(pub u32);

impl L2CacheAcsFailIntClr {
    pub const fn set_l2_cache_fail_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheAcsFailIntRaw(pub u32);

impl L2CacheAcsFailIntRaw {
    pub const fn l2_cache_fail_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l2_cache_fail_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheAcsFailIntSt(pub u32);

impl L2CacheAcsFailIntSt {
    pub const fn l2_cache_fail_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheAcsCntCtrl(pub u32);

impl L2CacheAcsCntCtrl {
    pub const fn l2_ibus0_cnt_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_l2_ibus0_cnt_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn l2_ibus1_cnt_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_l2_ibus1_cnt_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn l2_ibus2_cnt_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn l2_ibus3_cnt_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn l2_dbus0_cnt_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_l2_dbus0_cnt_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn l2_dbus1_cnt_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_l2_dbus1_cnt_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn l2_dbus2_cnt_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn l2_dbus3_cnt_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_l2_ibus0_cnt_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_l2_ibus1_cnt_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn l2_ibus2_cnt_clr(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn l2_ibus3_cnt_clr(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_l2_dbus0_cnt_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_l2_dbus1_cnt_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn l2_dbus2_cnt_clr(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn l2_dbus3_cnt_clr(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2IbusAcsHitCnt(pub u32);

impl L2IbusAcsHitCnt {
    pub const fn l2_ibus_hit_cnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2IbusAcsMissCnt(pub u32);

impl L2IbusAcsMissCnt {
    pub const fn l2_ibus_miss_cnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2IbusAcsConflictCnt(pub u32);

impl L2IbusAcsConflictCnt {
    pub const fn l2_ibus_conflict_cnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2IbusAcsNxtlvlRdCnt(pub u32);

impl L2IbusAcsNxtlvlRdCnt {
    pub const fn l2_ibus_nxtlvl_rd_cnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2DbusAcsHitCnt(pub u32);

impl L2DbusAcsHitCnt {
    pub const fn l2_dbus_hit_cnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2DbusAcsMissCnt(pub u32);

impl L2DbusAcsMissCnt {
    pub const fn l2_dbus_miss_cnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2DbusAcsConflictCnt(pub u32);

impl L2DbusAcsConflictCnt {
    pub const fn l2_dbus_conflict_cnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2DbusAcsNxtlvlRdCnt(pub u32);

impl L2DbusAcsNxtlvlRdCnt {
    pub const fn l2_dbus_nxtlvl_rd_cnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2DbusAcsNxtlvlWrCnt(pub u32);

impl L2DbusAcsNxtlvlWrCnt {
    pub const fn l2_dbus_nxtlvl_wr_cnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheAcsFailIdAttr(pub u32);

impl L2CacheAcsFailIdAttr {
    pub const fn l2_cache_fail_id(self) -> u32 { get(self.0, 0, 16) }
    pub const fn l2_cache_fail_attr(self) -> u32 { get(self.0, 16, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheAcsFailAddr(pub u32);

impl L2CacheAcsFailAddr {
    pub const fn l2_cache_fail_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheSyncPreloadIntEna(pub u32);

impl L2CacheSyncPreloadIntEna {
    pub const fn l2_cache_pld_done_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l2_cache_pld_done_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn l2_cache_pld_err_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_l2_cache_pld_err_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheSyncPreloadIntClr(pub u32);

impl L2CacheSyncPreloadIntClr {
    pub const fn set_l2_cache_pld_done_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_l2_cache_pld_err_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheSyncPreloadIntRaw(pub u32);

impl L2CacheSyncPreloadIntRaw {
    pub const fn l2_cache_pld_done_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l2_cache_pld_done_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn l2_cache_pld_err_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_l2_cache_pld_err_int_raw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheSyncPreloadIntSt(pub u32);

impl L2CacheSyncPreloadIntSt {
    pub const fn l2_cache_pld_done_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn l2_cache_pld_err_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheSyncPreloadException(pub u32);

impl L2CacheSyncPreloadException {
    pub const fn l2_cache_pld_err_code(self) -> u32 { get(self.0, 10, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheSyncRstCtrl(pub u32);

impl L2CacheSyncRstCtrl {
    pub const fn l2_cache_sync_rst(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l2_cache_sync_rst(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CachePreloadRstCtrl(pub u32);

impl L2CachePreloadRstCtrl {
    pub const fn l2_cache_pld_rst(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l2_cache_pld_rst(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheAutoloadBufClrCtrl(pub u32);

impl L2CacheAutoloadBufClrCtrl {
    pub const fn l2_cache_ald_buf_clr(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l2_cache_ald_buf_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2UnallocateBufferClear(pub u32);

impl L2UnallocateBufferClear {
    pub const fn l2_cache_unalloc_clr(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l2_cache_unalloc_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheAccessAttrCtrl(pub u32);

impl L2CacheAccessAttrCtrl {
    pub const fn l2_cache_access_force_cc(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_l2_cache_access_force_cc(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn l2_cache_access_force_wb(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_l2_cache_access_force_wb(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn l2_cache_access_force_wma(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_l2_cache_access_force_wma(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn l2_cache_access_force_rma(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_l2_cache_access_force_rma(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2CacheObjectCtrl(pub u32);

impl L2CacheObjectCtrl {
    pub const fn l2_cache_tag_object(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_l2_cache_tag_object(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn l2_cache_mem_object(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_l2_cache_mem_object(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClockGate(pub u32);

impl ClockGate {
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

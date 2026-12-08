/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/dw_gdma_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct DwGdma {
    address: usize,
}

impl DwGdma {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn id0(self) -> Reg<Id0, R> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn compver0(self) -> Reg<Compver0, R> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn cfg0(self) -> Reg<Cfg0, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn chen0(self) -> Reg<Chen0, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn chen1(self) -> Reg<Chen1, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn intstatus0(self) -> Reg<Intstatus0, R> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn commonreg_intclear0(self) -> Reg<CommonregIntclear0, W> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn commonreg_intstatus_enable0(self) -> Reg<CommonregIntstatusEnable0, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn commonreg_intsignal_enable0(self) -> Reg<CommonregIntsignalEnable0, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn commonreg_intstatus0(self) -> Reg<CommonregIntstatus0, R> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn reset0(self) -> Reg<Reset0, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn lowpower_cfg0(self) -> Reg<LowpowerCfg0, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn lowpower_cfg1(self) -> Reg<LowpowerCfg1, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn ch_sar0(self, n: usize) -> Reg<ChSar0, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x100 + (n - 1) * 0x100) } }
    pub const fn ch_sar1(self, n: usize) -> Reg<ChSar1, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x104 + (n - 1) * 0x100) } }
    pub const fn ch_dar0(self, n: usize) -> Reg<ChDar0, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x108 + (n - 1) * 0x100) } }
    pub const fn ch_dar1(self, n: usize) -> Reg<ChDar1, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x10c + (n - 1) * 0x100) } }
    pub const fn ch_block_ts0(self, n: usize) -> Reg<ChBlockTs0, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x110 + (n - 1) * 0x100) } }
    pub const fn ch_ctl0(self, n: usize) -> Reg<ChCtl0, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x118 + (n - 1) * 0x100) } }
    pub const fn ch_ctl1(self, n: usize) -> Reg<ChCtl1, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x11c + (n - 1) * 0x100) } }
    pub const fn ch_cfg0(self, n: usize) -> Reg<ChCfg0, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x120 + (n - 1) * 0x100) } }
    pub const fn ch_cfg1(self, n: usize) -> Reg<ChCfg1, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x124 + (n - 1) * 0x100) } }
    pub const fn ch_llp0(self, n: usize) -> Reg<ChLlp0, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x128 + (n - 1) * 0x100) } }
    pub const fn ch_llp1(self, n: usize) -> Reg<ChLlp1, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x12c + (n - 1) * 0x100) } }
    pub const fn ch_status0(self, n: usize) -> Reg<ChStatus0, R> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x130 + (n - 1) * 0x100) } }
    pub const fn ch_status1(self, n: usize) -> Reg<ChStatus1, R> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x134 + (n - 1) * 0x100) } }
    pub const fn ch_swhssrc0(self, n: usize) -> Reg<ChSwhssrc0, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x138 + (n - 1) * 0x100) } }
    pub const fn ch_swhsdst0(self, n: usize) -> Reg<ChSwhsdst0, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x140 + (n - 1) * 0x100) } }
    pub const fn ch_blk_tfr_resumereq0(self, n: usize) -> Reg<ChBlkTfrResumereq0, W> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x148 + (n - 1) * 0x100) } }
    pub const fn ch_axi_id0(self, n: usize) -> Reg<ChAxiId0, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x150 + (n - 1) * 0x100) } }
    pub const fn ch_axi_qos0(self, n: usize) -> Reg<ChAxiQos0, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x158 + (n - 1) * 0x100) } }
    pub const fn ch_sstat0(self, n: usize) -> Reg<ChSstat0, R> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x160 + (n - 1) * 0x100) } }
    pub const fn ch_dstat0(self, n: usize) -> Reg<ChDstat0, R> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x168 + (n - 1) * 0x100) } }
    pub const fn ch_sstatar0(self, n: usize) -> Reg<ChSstatar0, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x170 + (n - 1) * 0x100) } }
    pub const fn ch_sstatar1(self, n: usize) -> Reg<ChSstatar1, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x174 + (n - 1) * 0x100) } }
    pub const fn ch_dstatar0(self, n: usize) -> Reg<ChDstatar0, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x178 + (n - 1) * 0x100) } }
    pub const fn ch_dstatar1(self, n: usize) -> Reg<ChDstatar1, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x17c + (n - 1) * 0x100) } }
    pub const fn ch_intstatus_enable0(self, n: usize) -> Reg<ChIntstatusEnable0, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x180 + (n - 1) * 0x100) } }
    pub const fn ch_intstatus_enable1(self, n: usize) -> Reg<ChIntstatusEnable1, R> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x184 + (n - 1) * 0x100) } }
    pub const fn ch_intstatus0(self, n: usize) -> Reg<ChIntstatus0, R> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x188 + (n - 1) * 0x100) } }
    pub const fn ch_intstatus1(self, n: usize) -> Reg<ChIntstatus1, R> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x18c + (n - 1) * 0x100) } }
    pub const fn ch_intsignal_enable0(self, n: usize) -> Reg<ChIntsignalEnable0, RW> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x190 + (n - 1) * 0x100) } }
    pub const fn ch_intsignal_enable1(self, n: usize) -> Reg<ChIntsignalEnable1, R> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x194 + (n - 1) * 0x100) } }
    pub const fn ch_intclear0(self, n: usize) -> Reg<ChIntclear0, W> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x198 + (n - 1) * 0x100) } }
    pub const fn ch_intclear1(self, n: usize) -> Reg<ChIntclear1, W> { assert!(1 <= n && n < 5); unsafe { Reg::new(self.address + 0x19c + (n - 1) * 0x100) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Id0(pub u32);

impl Id0 {
    pub const fn dmac_id(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Compver0(pub u32);

impl Compver0 {
    pub const fn dmac_compver(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cfg0(pub u32);

impl Cfg0 {
    pub const fn dmac_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dmac_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn int_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_int_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Chen0(pub u32);

impl Chen0 {
    pub const fn ch1_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch1_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch2_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch2_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch3_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ch3_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ch4_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ch4_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_ch1_en_we(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_ch2_en_we(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_ch3_en_we(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_ch4_en_we(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ch1_susp(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ch1_susp(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ch2_susp(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_ch2_susp(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn ch3_susp(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_ch3_susp(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn ch4_susp(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_ch4_susp(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_ch1_susp_we(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_ch2_susp_we(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_ch3_susp_we(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_ch4_susp_we(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Chen1(pub u32);

impl Chen1 {
    pub const fn ch1_abort(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch1_abort(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch2_abort(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch2_abort(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch3_abort(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ch3_abort(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ch4_abort(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ch4_abort(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_ch1_abort_we(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_ch2_abort_we(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_ch3_abort_we(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_ch4_abort_we(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intstatus0(pub u32);

impl Intstatus0 {
    pub const fn ch1_intstat(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn ch2_intstat(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn ch3_intstat(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn ch4_intstat(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn commonreg_intstat(self) -> bool { get(self.0, 16, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CommonregIntclear0(pub u32);

impl CommonregIntclear0 {
    pub const fn set_clear_slvif_commonreg_dec_err_intstat(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_clear_slvif_commonreg_wr2ro_err_intstat(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_clear_slvif_commonreg_rd2wo_err_intstat(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_clear_slvif_commonreg_wronhold_err_intstat(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_clear_slvif_commonreg_wrparity_err_intstat(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_clear_slvif_undefinedreg_dec_err_intstat(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_clear_mxif1_rch0_eccprot_correrr_intstat(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_clear_mxif1_rch0_eccprot_uncorrerr_intstat(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_clear_mxif1_rch1_eccprot_correrr_intstat(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_clear_mxif1_rch1_eccprot_uncorrerr_intstat(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_clear_mxif1_bch_eccprot_correrr_intstat(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_clear_mxif1_bch_eccprot_uncorrerr_intstat(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_clear_mxif2_rch0_eccprot_correrr_intstat(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_clear_mxif2_rch0_eccprot_uncorrerr_intstat(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_clear_mxif2_rch1_eccprot_correrr_intstat(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_clear_mxif2_rch1_eccprot_uncorrerr_intstat(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_clear_mxif2_bch_eccprot_correrr_intstat(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_clear_mxif2_bch_eccprot_uncorrerr_intstat(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CommonregIntstatusEnable0(pub u32);

impl CommonregIntstatusEnable0 {
    pub const fn enable_slvif_commonreg_dec_err_intstat(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_enable_slvif_commonreg_dec_err_intstat(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn enable_slvif_commonreg_wr2ro_err_intstat(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_enable_slvif_commonreg_wr2ro_err_intstat(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn enable_slvif_commonreg_rd2wo_err_intstat(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_enable_slvif_commonreg_rd2wo_err_intstat(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn enable_slvif_commonreg_wronhold_err_intstat(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_enable_slvif_commonreg_wronhold_err_intstat(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn enable_slvif_commonreg_wrparity_err_intstat(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn enable_slvif_undefinedreg_dec_err_intstat(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_enable_slvif_undefinedreg_dec_err_intstat(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn enable_mxif1_rch0_eccprot_correrr_intstat(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn enable_mxif1_rch0_eccprot_uncorrerr_intstat(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn enable_mxif1_rch1_eccprot_correrr_intstat(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn enable_mxif1_rch1_eccprot_uncorrerr_intstat(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn enable_mxif1_bch_eccprot_correrr_intstat(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn enable_mxif1_bch_eccprot_uncorrerr_intstat(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn enable_mxif2_rch0_eccprot_correrr_intstat(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn enable_mxif2_rch0_eccprot_uncorrerr_intstat(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn enable_mxif2_rch1_eccprot_correrr_intstat(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn enable_mxif2_rch1_eccprot_uncorrerr_intstat(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn enable_mxif2_bch_eccprot_correrr_intstat(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn enable_mxif2_bch_eccprot_uncorrerr_intstat(self) -> bool { get(self.0, 20, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CommonregIntsignalEnable0(pub u32);

impl CommonregIntsignalEnable0 {
    pub const fn enable_slvif_commonreg_dec_err_intsignal(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_enable_slvif_commonreg_dec_err_intsignal(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn enable_slvif_commonreg_wr2ro_err_intsignal(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_enable_slvif_commonreg_wr2ro_err_intsignal(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn enable_slvif_commonreg_rd2wo_err_intsignal(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_enable_slvif_commonreg_rd2wo_err_intsignal(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn enable_slvif_commonreg_wronhold_err_intsignal(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_enable_slvif_commonreg_wronhold_err_intsignal(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn enable_slvif_commonreg_wrparity_err_intsignal(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn enable_slvif_undefinedreg_dec_err_intsignal(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_enable_slvif_undefinedreg_dec_err_intsignal(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn enable_mxif1_rch0_eccprot_correrr_intsignal(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn enable_mxif1_rch0_eccprot_uncorrerr_intsignal(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn enable_mxif1_rch1_eccprot_correrr_intsignal(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn enable_mxif1_rch1_eccprot_uncorrerr_intsignal(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn enable_mxif1_bch_eccprot_correrr_intsignal(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn enable_mxif1_bch_eccprot_uncorrerr_intsignal(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn enable_mxif2_rch0_eccprot_correrr_intsignal(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn enable_mxif2_rch0_eccprot_uncorrerr_intsignal(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn enable_mxif2_rch1_eccprot_correrr_intsignal(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn enable_mxif2_rch1_eccprot_uncorrerr_intsignal(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn enable_mxif2_bch_eccprot_correrr_intsignal(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn enable_mxif2_bch_eccprot_uncorrerr_intsignal(self) -> bool { get(self.0, 20, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CommonregIntstatus0(pub u32);

impl CommonregIntstatus0 {
    pub const fn slvif_commonreg_dec_err_intstat(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn slvif_commonreg_wr2ro_err_intstat(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn slvif_commonreg_rd2wo_err_intstat(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn slvif_commonreg_wronhold_err_intstat(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn slvif_commonreg_wrparity_err_intstat(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn slvif_undefinedreg_dec_err_intstat(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn mxif1_rch0_eccprot_correrr_intstat(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn mxif1_rch0_eccprot_uncorrerr_intstat(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn mxif1_rch1_eccprot_correrr_intstat(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn mxif1_rch1_eccprot_uncorrerr_intstat(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn mxif1_bch_eccprot_correrr_intstat(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn mxif1_bch_eccprot_uncorrerr_intstat(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn mxif2_rch0_eccprot_correrr_intstat(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn mxif2_rch0_eccprot_uncorrerr_intstat(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn mxif2_rch1_eccprot_correrr_intstat(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn mxif2_rch1_eccprot_uncorrerr_intstat(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn mxif2_bch_eccprot_correrr_intstat(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn mxif2_bch_eccprot_uncorrerr_intstat(self) -> bool { get(self.0, 20, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Reset0(pub u32);

impl Reset0 {
    pub const fn dmac_rst(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dmac_rst(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LowpowerCfg0(pub u32);

impl LowpowerCfg0 {
    pub const fn gbl_cslp_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gbl_cslp_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn chnl_cslp_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_chnl_cslp_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn sbiu_cslp_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_sbiu_cslp_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn mxif_cslp_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_mxif_cslp_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LowpowerCfg1(pub u32);

impl LowpowerCfg1 {
    pub const fn glch_lpdly(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_glch_lpdly(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn sbiu_lpdly(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_sbiu_lpdly(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn mxif_lpdly(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_mxif_lpdly(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChSar0(pub u32);

impl ChSar0 {
    pub const fn ch_sar0(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ch_sar0(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChSar1(pub u32);

impl ChSar1 {
    pub const fn ch_sar1(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ch_sar1(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChDar0(pub u32);

impl ChDar0 {
    pub const fn ch_dar0(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ch_dar0(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChDar1(pub u32);

impl ChDar1 {
    pub const fn ch_dar1(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ch_dar1(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChBlockTs0(pub u32);

impl ChBlockTs0 {
    pub const fn ch_block_ts(self) -> u32 { get(self.0, 0, 22) }
    pub const fn set_ch_block_ts(&mut self, value: u32) { set(&mut self.0, 0, 22, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChCtl0(pub u32);

impl ChCtl0 {
    pub const fn ch_sms(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch_sms(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch_dms(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ch_dms(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ch_sinc(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ch_sinc(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ch_dinc(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ch_dinc(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ch_src_tr_width(self) -> u32 { get(self.0, 8, 3) }
    pub const fn set_ch_src_tr_width(&mut self, value: u32) { set(&mut self.0, 8, 3, value) }
    pub const fn ch_dst_tr_width(self) -> u32 { get(self.0, 11, 3) }
    pub const fn set_ch_dst_tr_width(&mut self, value: u32) { set(&mut self.0, 11, 3, value) }
    pub const fn ch_src_msize(self) -> u32 { get(self.0, 14, 4) }
    pub const fn set_ch_src_msize(&mut self, value: u32) { set(&mut self.0, 14, 4, value) }
    pub const fn ch_dst_msize(self) -> u32 { get(self.0, 18, 4) }
    pub const fn set_ch_dst_msize(&mut self, value: u32) { set(&mut self.0, 18, 4, value) }
    pub const fn ch_ar_cache(self) -> u32 { get(self.0, 22, 4) }
    pub const fn set_ch_ar_cache(&mut self, value: u32) { set(&mut self.0, 22, 4, value) }
    pub const fn ch_aw_cache(self) -> u32 { get(self.0, 26, 4) }
    pub const fn set_ch_aw_cache(&mut self, value: u32) { set(&mut self.0, 26, 4, value) }
    pub const fn ch_nonposted_lastwrite_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_ch_nonposted_lastwrite_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChCtl1(pub u32);

impl ChCtl1 {
    pub const fn ch_ar_prot(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_ch_ar_prot(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn ch_aw_prot(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_ch_aw_prot(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
    pub const fn ch_arlen_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ch_arlen_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ch_arlen(self) -> u32 { get(self.0, 7, 8) }
    pub const fn set_ch_arlen(&mut self, value: u32) { set(&mut self.0, 7, 8, value) }
    pub const fn ch_awlen_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_ch_awlen_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn ch_awlen(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_ch_awlen(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn ch_src_stat_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_ch_src_stat_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn ch_dst_stat_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_ch_dst_stat_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn ch_ioc_blktfr(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_ch_ioc_blktfr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn ch_shadowreg_or_lli_last(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_ch_shadowreg_or_lli_last(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ch_shadowreg_or_lli_valid(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ch_shadowreg_or_lli_valid(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChCfg0(pub u32);

impl ChCfg0 {
    pub const fn ch_src_multblk_type(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_ch_src_multblk_type(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn ch_dst_multblk_type(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_ch_dst_multblk_type(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn ch_rd_uid(self) -> u32 { get(self.0, 18, 4) }
    pub const fn ch_wr_uid(self) -> u32 { get(self.0, 25, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChCfg1(pub u32);

impl ChCfg1 {
    pub const fn ch_tt_fc(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_ch_tt_fc(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn ch_hs_sel_src(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ch_hs_sel_src(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ch_hs_sel_dst(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ch_hs_sel_dst(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ch_src_hwhs_pol(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn ch_dst_hwhs_pol(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn ch_src_per(self) -> u32 { get(self.0, 7, 2) }
    pub const fn set_ch_src_per(&mut self, value: u32) { set(&mut self.0, 7, 2, value) }
    pub const fn ch_dst_per(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_ch_dst_per(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn ch_ch_prior(self) -> u32 { get(self.0, 17, 3) }
    pub const fn set_ch_ch_prior(&mut self, value: u32) { set(&mut self.0, 17, 3, value) }
    pub const fn ch_lock_ch(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn ch_lock_ch_l(self) -> u32 { get(self.0, 21, 2) }
    pub const fn ch_src_osr_lmt(self) -> u32 { get(self.0, 23, 4) }
    pub const fn set_ch_src_osr_lmt(&mut self, value: u32) { set(&mut self.0, 23, 4, value) }
    pub const fn ch_dst_osr_lmt(self) -> u32 { get(self.0, 27, 4) }
    pub const fn set_ch_dst_osr_lmt(&mut self, value: u32) { set(&mut self.0, 27, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChLlp0(pub u32);

impl ChLlp0 {
    pub const fn ch_lms(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch_lms(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch_loc0(self) -> u32 { get(self.0, 6, 26) }
    pub const fn set_ch_loc0(&mut self, value: u32) { set(&mut self.0, 6, 26, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChLlp1(pub u32);

impl ChLlp1 {
    pub const fn ch_loc1(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ch_loc1(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChStatus0(pub u32);

impl ChStatus0 {
    pub const fn ch_cmpltd_blk_tfr_size(self) -> u32 { get(self.0, 0, 22) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChStatus1(pub u32);

impl ChStatus1 {
    pub const fn ch_data_left_in_fifo(self) -> u32 { get(self.0, 0, 15) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChSwhssrc0(pub u32);

impl ChSwhssrc0 {
    pub const fn ch_swhs_req_src(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch_swhs_req_src(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_ch_swhs_req_src_we(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch_swhs_sglreq_src(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ch_swhs_sglreq_src(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_ch_swhs_sglreq_src_we(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ch_swhs_lst_src(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ch_swhs_lst_src(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_ch_swhs_lst_src_we(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChSwhsdst0(pub u32);

impl ChSwhsdst0 {
    pub const fn ch_swhs_req_dst(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch_swhs_req_dst(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_ch_swhs_req_dst_we(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch_swhs_sglreq_dst(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ch_swhs_sglreq_dst(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_ch_swhs_sglreq_dst_we(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ch_swhs_lst_dst(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ch_swhs_lst_dst(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_ch_swhs_lst_dst_we(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChBlkTfrResumereq0(pub u32);

impl ChBlkTfrResumereq0 {
    pub const fn set_ch_blk_tfr_resumereq(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChAxiId0(pub u32);

impl ChAxiId0 {
    pub const fn ch_axi_read_id_suffix(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch_axi_read_id_suffix(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch_axi_write_id_suffix(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ch_axi_write_id_suffix(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChAxiQos0(pub u32);

impl ChAxiQos0 {
    pub const fn ch_axi_awqos(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_ch_axi_awqos(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn ch_axi_arqos(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_ch_axi_arqos(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChSstat0(pub u32);

impl ChSstat0 {
    pub const fn ch_sstat(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChDstat0(pub u32);

impl ChDstat0 {
    pub const fn ch_dstat(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChSstatar0(pub u32);

impl ChSstatar0 {
    pub const fn ch_sstatar0(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ch_sstatar0(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChSstatar1(pub u32);

impl ChSstatar1 {
    pub const fn ch_sstatar1(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ch_sstatar1(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChDstatar0(pub u32);

impl ChDstatar0 {
    pub const fn ch_dstatar0(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ch_dstatar0(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChDstatar1(pub u32);

impl ChDstatar1 {
    pub const fn ch_dstatar1(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ch_dstatar1(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChIntstatusEnable0(pub u32);

impl ChIntstatusEnable0 {
    pub const fn ch_enable_block_tfr_done_intstat(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch_enable_block_tfr_done_intstat(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch_enable_dma_tfr_done_intstat(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch_enable_dma_tfr_done_intstat(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch_enable_src_transcomp_intstat(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ch_enable_src_transcomp_intstat(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ch_enable_dst_transcomp_intstat(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ch_enable_dst_transcomp_intstat(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ch_enable_src_dec_err_intstat(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ch_enable_src_dec_err_intstat(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ch_enable_dst_dec_err_intstat(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ch_enable_dst_dec_err_intstat(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ch_enable_src_slv_err_intstat(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ch_enable_src_slv_err_intstat(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ch_enable_dst_slv_err_intstat(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ch_enable_dst_slv_err_intstat(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ch_enable_lli_rd_dec_err_intstat(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ch_enable_lli_rd_dec_err_intstat(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ch_enable_lli_wr_dec_err_intstat(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ch_enable_lli_wr_dec_err_intstat(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ch_enable_lli_rd_slv_err_intstat(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ch_enable_lli_rd_slv_err_intstat(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ch_enable_lli_wr_slv_err_intstat(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_ch_enable_lli_wr_slv_err_intstat(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn ch_enable_shadowreg_or_lli_invalid_err_intstat(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ch_enable_shadowreg_or_lli_invalid_err_intstat(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ch_enable_slvif_multiblktype_err_intstat(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ch_enable_slvif_multiblktype_err_intstat(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ch_enable_slvif_dec_err_intstat(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ch_enable_slvif_dec_err_intstat(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ch_enable_slvif_wr2ro_err_intstat(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_ch_enable_slvif_wr2ro_err_intstat(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn ch_enable_slvif_rd2rwo_err_intstat(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_ch_enable_slvif_rd2rwo_err_intstat(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn ch_enable_slvif_wronchen_err_intstat(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_ch_enable_slvif_wronchen_err_intstat(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn ch_enable_slvif_shadowreg_wron_valid_err_intstat(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_ch_enable_slvif_shadowreg_wron_valid_err_intstat(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn ch_enable_slvif_wronhold_err_intstat(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_ch_enable_slvif_wronhold_err_intstat(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn ch_enable_slvif_wrparity_err_intstat(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn ch_enable_ch_lock_cleared_intstat(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_ch_enable_ch_lock_cleared_intstat(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn ch_enable_ch_src_suspended_intstat(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_ch_enable_ch_src_suspended_intstat(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn ch_enable_ch_suspended_intstat(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_ch_enable_ch_suspended_intstat(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn ch_enable_ch_disabled_intstat(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_ch_enable_ch_disabled_intstat(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ch_enable_ch_aborted_intstat(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ch_enable_ch_aborted_intstat(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChIntstatusEnable1(pub u32);

impl ChIntstatusEnable1 {
    pub const fn ch_enable_ecc_prot_chmem_correrr_intstat(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn ch_enable_ecc_prot_chmem_uncorrerr_intstat(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn ch_enable_ecc_prot_uidmem_correrr_intstat(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn ch_enable_ecc_prot_uidmem_uncorrerr_intstat(self) -> bool { get(self.0, 3, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChIntstatus0(pub u32);

impl ChIntstatus0 {
    pub const fn ch_block_tfr_done_intstat(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn ch_dma_tfr_done_intstat(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn ch_src_transcomp_intstat(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn ch_dst_transcomp_intstat(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn ch_src_dec_err_intstat(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn ch_dst_dec_err_intstat(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn ch_src_slv_err_intstat(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn ch_dst_slv_err_intstat(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn ch_lli_rd_dec_err_intstat(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn ch_lli_wr_dec_err_intstat(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn ch_lli_rd_slv_err_intstat(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn ch_lli_wr_slv_err_intstat(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn ch_shadowreg_or_lli_invalid_err_intstat(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn ch_slvif_multiblktype_err_intstat(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn ch_slvif_dec_err_intstat(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn ch_slvif_wr2ro_err_intstat(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn ch_slvif_rd2rwo_err_intstat(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn ch_slvif_wronchen_err_intstat(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn ch_slvif_shadowreg_wron_valid_err_intstat(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn ch_slvif_wronhold_err_intstat(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn ch_slvif_wrparity_err_intstat(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn ch_ch_lock_cleared_intstat(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn ch_ch_src_suspended_intstat(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn ch_ch_suspended_intstat(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn ch_ch_disabled_intstat(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn ch_ch_aborted_intstat(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChIntstatus1(pub u32);

impl ChIntstatus1 {
    pub const fn ch_ecc_prot_chmem_correrr_intstat(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn ch_ecc_prot_chmem_uncorrerr_intstat(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn ch_ecc_prot_uidmem_correrr_intstat(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn ch_ecc_prot_uidmem_uncorrerr_intstat(self) -> bool { get(self.0, 3, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChIntsignalEnable0(pub u32);

impl ChIntsignalEnable0 {
    pub const fn ch_enable_block_tfr_done_intsignal(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch_enable_block_tfr_done_intsignal(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch_enable_dma_tfr_done_intsignal(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch_enable_dma_tfr_done_intsignal(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch_enable_src_transcomp_intsignal(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ch_enable_src_transcomp_intsignal(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ch_enable_dst_transcomp_intsignal(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ch_enable_dst_transcomp_intsignal(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ch_enable_src_dec_err_intsignal(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ch_enable_src_dec_err_intsignal(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ch_enable_dst_dec_err_intsignal(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ch_enable_dst_dec_err_intsignal(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ch_enable_src_slv_err_intsignal(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ch_enable_src_slv_err_intsignal(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ch_enable_dst_slv_err_intsignal(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ch_enable_dst_slv_err_intsignal(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ch_enable_lli_rd_dec_err_intsignal(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ch_enable_lli_rd_dec_err_intsignal(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ch_enable_lli_wr_dec_err_intsignal(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ch_enable_lli_wr_dec_err_intsignal(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ch_enable_lli_rd_slv_err_intsignal(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ch_enable_lli_rd_slv_err_intsignal(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ch_enable_lli_wr_slv_err_intsignal(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_ch_enable_lli_wr_slv_err_intsignal(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn ch_enable_shadowreg_or_lli_invalid_err_intsignal(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ch_enable_shadowreg_or_lli_invalid_err_intsignal(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ch_enable_slvif_multiblktype_err_intsignal(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ch_enable_slvif_multiblktype_err_intsignal(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ch_enable_slvif_dec_err_intsignal(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ch_enable_slvif_dec_err_intsignal(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ch_enable_slvif_wr2ro_err_intsignal(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_ch_enable_slvif_wr2ro_err_intsignal(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn ch_enable_slvif_rd2rwo_err_intsignal(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_ch_enable_slvif_rd2rwo_err_intsignal(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn ch_enable_slvif_wronchen_err_intsignal(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_ch_enable_slvif_wronchen_err_intsignal(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn ch_enable_slvif_shadowreg_wron_valid_err_intsignal(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_ch_enable_slvif_shadowreg_wron_valid_err_intsignal(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn ch_enable_slvif_wronhold_err_intsignal(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_ch_enable_slvif_wronhold_err_intsignal(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn ch_enable_slvif_wrparity_err_intsignal(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn ch_enable_ch_lock_cleared_intsignal(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_ch_enable_ch_lock_cleared_intsignal(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn ch_enable_ch_src_suspended_intsignal(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_ch_enable_ch_src_suspended_intsignal(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn ch_enable_ch_suspended_intsignal(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_ch_enable_ch_suspended_intsignal(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn ch_enable_ch_disabled_intsignal(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_ch_enable_ch_disabled_intsignal(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ch_enable_ch_aborted_intsignal(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ch_enable_ch_aborted_intsignal(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChIntsignalEnable1(pub u32);

impl ChIntsignalEnable1 {
    pub const fn ch_enable_ecc_prot_chmem_correrr_intsignal(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn ch_enable_ecc_prot_chmem_uncorrerr_intsignal(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn ch_enable_ecc_prot_uidmem_correrr_intsignal(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn ch_enable_ecc_prot_uidmem_uncorrerr_intsignal(self) -> bool { get(self.0, 3, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChIntclear0(pub u32);

impl ChIntclear0 {
    pub const fn set_ch_clear_block_tfr_done_intstat(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_ch_clear_dma_tfr_done_intstat(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_ch_clear_src_transcomp_intstat(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_ch_clear_dst_transcomp_intstat(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_ch_clear_src_dec_err_intstat(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_ch_clear_dst_dec_err_intstat(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_ch_clear_src_slv_err_intstat(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_ch_clear_dst_slv_err_intstat(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_ch_clear_lli_rd_dec_err_intstat(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_ch_clear_lli_wr_dec_err_intstat(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_ch_clear_lli_rd_slv_err_intstat(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_ch_clear_lli_wr_slv_err_intstat(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_ch_clear_shadowreg_or_lli_invalid_err_intstat(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_ch_clear_slvif_multiblktype_err_intstat(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_ch_clear_slvif_dec_err_intstat(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_ch_clear_slvif_wr2ro_err_intstat(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_ch_clear_slvif_rd2rwo_err_intstat(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_ch_clear_slvif_wronchen_err_intstat(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_ch_clear_slvif_shadowreg_wron_valid_err_intstat(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_ch_clear_slvif_wronhold_err_intstat(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_ch_clear_slvif_wrparity_err_intstat(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_ch_clear_ch_lock_cleared_intstat(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_ch_clear_ch_src_suspended_intstat(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_ch_clear_ch_suspended_intstat(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_ch_clear_ch_disabled_intstat(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_ch_clear_ch_aborted_intstat(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChIntclear1(pub u32);

impl ChIntclear1 {
    pub const fn set_ch_clear_ecc_prot_chmem_correrr_intstat(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_ch_clear_ecc_prot_chmem_uncorrerr_intstat(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_ch_clear_ecc_prot_uidmem_correrr_intstat(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_ch_clear_ecc_prot_uidmem_uncorrerr_intstat(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

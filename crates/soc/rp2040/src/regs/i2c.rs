/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2040.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct I2c {
    address: usize,
}

impl I2c {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn con(self) -> Reg<Con, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn tar(self) -> Reg<Tar, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn sar(self) -> Reg<Sar, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn data_cmd(self) -> Reg<DataCmd, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn ss_scl_hcnt(self) -> Reg<SsSclHcnt, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn ss_scl_lcnt(self) -> Reg<SsSclLcnt, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn fs_scl_hcnt(self) -> Reg<FsSclHcnt, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn fs_scl_lcnt(self) -> Reg<FsSclLcnt, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn intr_stat(self) -> Reg<IntrStat, R> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn intr_mask(self) -> Reg<IntrMask, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn raw_intr_stat(self) -> Reg<RawIntrStat, R> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn rx_tl(self) -> Reg<RxTl, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn tx_tl(self) -> Reg<TxTl, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn clr_intr(self) -> Reg<ClrIntr, R> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn clr_rx_under(self) -> Reg<ClrRxUnder, R> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn clr_rx_over(self) -> Reg<ClrRxOver, R> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn clr_tx_over(self) -> Reg<ClrTxOver, R> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn clr_rd_req(self) -> Reg<ClrRdReq, R> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn clr_tx_abrt(self) -> Reg<ClrTxAbrt, R> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn clr_rx_done(self) -> Reg<ClrRxDone, R> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn clr_activity(self) -> Reg<ClrActivity, R> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn clr_stop_det(self) -> Reg<ClrStopDet, R> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn clr_start_det(self) -> Reg<ClrStartDet, R> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn clr_gen_call(self) -> Reg<ClrGenCall, R> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn enable(self) -> Reg<Enable, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn status(self) -> Reg<Status, R> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn txflr(self) -> Reg<Txflr, R> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn rxflr(self) -> Reg<Rxflr, R> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn sda_hold(self) -> Reg<SdaHold, RW> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn tx_abrt_source(self) -> Reg<TxAbrtSource, R> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn slv_data_nack_only(self) -> Reg<SlvDataNackOnly, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn dma_cr(self) -> Reg<DmaCr, RW> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn dma_tdlr(self) -> Reg<DmaTdlr, RW> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn dma_rdlr(self) -> Reg<DmaRdlr, RW> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn sda_setup(self) -> Reg<SdaSetup, RW> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn ack_general_call(self) -> Reg<AckGeneralCall, RW> { unsafe { Reg::new(self.address + 0x98) } }
    pub const fn enable_status(self) -> Reg<EnableStatus, R> { unsafe { Reg::new(self.address + 0x9c) } }
    pub const fn fs_spklen(self) -> Reg<FsSpklen, RW> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn clr_restart_det(self) -> Reg<ClrRestartDet, R> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn comp_param_1(self) -> Reg<CompParam1, R> { unsafe { Reg::new(self.address + 0xf4) } }
    pub const fn comp_version(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0xf8) } }
    pub const fn comp_type(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0xfc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Con(pub u32);

impl Con {
    pub const fn master_mode(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_master_mode(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn speed(self) -> u32 { get(self.0, 1, 2) }
    pub const fn set_speed(&mut self, value: u32) { set(&mut self.0, 1, 2, value) }
    pub const fn ic_10bitaddr_slave(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ic_10bitaddr_slave(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ic_10bitaddr_master(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ic_10bitaddr_master(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ic_restart_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ic_restart_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ic_slave_disable(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ic_slave_disable(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn stop_det_ifaddressed(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_stop_det_ifaddressed(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn tx_empty_ctrl(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_tx_empty_ctrl(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn rx_fifo_full_hld_ctrl(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_rx_fifo_full_hld_ctrl(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn stop_det_if_master_active(self) -> bool { get(self.0, 10, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Tar(pub u32);

impl Tar {
    pub const fn ic_tar(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_ic_tar(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
    pub const fn gc_or_start(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gc_or_start(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn special(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_special(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Sar(pub u32);

impl Sar {
    pub const fn ic_sar(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_ic_sar(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DataCmd(pub u32);

impl DataCmd {
    pub const fn dat(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_dat(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn cmd(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_cmd(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn stop(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_stop(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn restart(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_restart(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn first_data_byte(self) -> bool { get(self.0, 11, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SsSclHcnt(pub u32);

impl SsSclHcnt {
    pub const fn ic_ss_scl_hcnt(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_ic_ss_scl_hcnt(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SsSclLcnt(pub u32);

impl SsSclLcnt {
    pub const fn ic_ss_scl_lcnt(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_ic_ss_scl_lcnt(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FsSclHcnt(pub u32);

impl FsSclHcnt {
    pub const fn ic_fs_scl_hcnt(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_ic_fs_scl_hcnt(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FsSclLcnt(pub u32);

impl FsSclLcnt {
    pub const fn ic_fs_scl_lcnt(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_ic_fs_scl_lcnt(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntrStat(pub u32);

impl IntrStat {
    pub const fn r_rx_under(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn r_rx_over(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn r_rx_full(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn r_tx_over(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn r_tx_empty(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn r_rd_req(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn r_tx_abrt(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn r_rx_done(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn r_activity(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn r_stop_det(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn r_start_det(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn r_gen_call(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn r_restart_det(self) -> bool { get(self.0, 12, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntrMask(pub u32);

impl IntrMask {
    pub const fn m_rx_under(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_m_rx_under(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn m_rx_over(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_m_rx_over(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn m_rx_full(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_m_rx_full(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn m_tx_over(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_m_tx_over(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn m_tx_empty(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_m_tx_empty(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn m_rd_req(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_m_rd_req(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn m_tx_abrt(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_m_tx_abrt(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn m_rx_done(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_m_rx_done(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn m_activity(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_m_activity(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn m_stop_det(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_m_stop_det(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn m_start_det(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_m_start_det(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn m_gen_call(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_m_gen_call(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn m_restart_det(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_m_restart_det(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RawIntrStat(pub u32);

impl RawIntrStat {
    pub const fn rx_under(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn rx_over(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn rx_full(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn tx_over(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn tx_empty(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn rd_req(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn tx_abrt(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn rx_done(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn activity(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn stop_det(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn start_det(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gen_call(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn restart_det(self) -> bool { get(self.0, 12, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxTl(pub u32);

impl RxTl {
    pub const fn rx_tl(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_rx_tl(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxTl(pub u32);

impl TxTl {
    pub const fn tx_tl(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_tx_tl(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClrIntr(pub u32);

impl ClrIntr {
    pub const fn clr_intr(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClrRxUnder(pub u32);

impl ClrRxUnder {
    pub const fn clr_rx_under(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClrRxOver(pub u32);

impl ClrRxOver {
    pub const fn clr_rx_over(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClrTxOver(pub u32);

impl ClrTxOver {
    pub const fn clr_tx_over(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClrRdReq(pub u32);

impl ClrRdReq {
    pub const fn clr_rd_req(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClrTxAbrt(pub u32);

impl ClrTxAbrt {
    pub const fn clr_tx_abrt(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClrRxDone(pub u32);

impl ClrRxDone {
    pub const fn clr_rx_done(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClrActivity(pub u32);

impl ClrActivity {
    pub const fn clr_activity(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClrStopDet(pub u32);

impl ClrStopDet {
    pub const fn clr_stop_det(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClrStartDet(pub u32);

impl ClrStartDet {
    pub const fn clr_start_det(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClrGenCall(pub u32);

impl ClrGenCall {
    pub const fn clr_gen_call(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Enable(pub u32);

impl Enable {
    pub const fn enable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_enable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn abort(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_abort(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn tx_cmd_block(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_tx_cmd_block(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status(pub u32);

impl Status {
    pub const fn activity(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn tfnf(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn tfe(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn rfne(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn rff(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn mst_activity(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn slv_activity(self) -> bool { get(self.0, 6, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Txflr(pub u32);

impl Txflr {
    pub const fn txflr(self) -> u32 { get(self.0, 0, 5) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Rxflr(pub u32);

impl Rxflr {
    pub const fn rxflr(self) -> u32 { get(self.0, 0, 5) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SdaHold(pub u32);

impl SdaHold {
    pub const fn ic_sda_tx_hold(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_ic_sda_tx_hold(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn ic_sda_rx_hold(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_ic_sda_rx_hold(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxAbrtSource(pub u32);

impl TxAbrtSource {
    pub const fn abrt_7b_addr_noack(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn abrt_10addr1_noack(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn abrt_10addr2_noack(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn abrt_txdata_noack(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn abrt_gcall_noack(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn abrt_gcall_read(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn abrt_hs_ackdet(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn abrt_sbyte_ackdet(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn abrt_hs_norstrt(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn abrt_sbyte_norstrt(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn abrt_10b_rd_norstrt(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn abrt_master_dis(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn arb_lost(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn abrt_slvflush_txfifo(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn abrt_slv_arblost(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn abrt_slvrd_intx(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn abrt_user_abrt(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn tx_flush_cnt(self) -> u32 { get(self.0, 23, 9) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlvDataNackOnly(pub u32);

impl SlvDataNackOnly {
    pub const fn nack(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nack(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaCr(pub u32);

impl DmaCr {
    pub const fn rdmae(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rdmae(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tdmae(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tdmae(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaTdlr(pub u32);

impl DmaTdlr {
    pub const fn dmatdl(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_dmatdl(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaRdlr(pub u32);

impl DmaRdlr {
    pub const fn dmardl(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_dmardl(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SdaSetup(pub u32);

impl SdaSetup {
    pub const fn sda_setup(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_sda_setup(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AckGeneralCall(pub u32);

impl AckGeneralCall {
    pub const fn ack_gen_call(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ack_gen_call(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EnableStatus(pub u32);

impl EnableStatus {
    pub const fn ic_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn slv_disabled_while_busy(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn slv_rx_data_lost(self) -> bool { get(self.0, 2, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FsSpklen(pub u32);

impl FsSpklen {
    pub const fn ic_fs_spklen(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_ic_fs_spklen(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClrRestartDet(pub u32);

impl ClrRestartDet {
    pub const fn clr_restart_det(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CompParam1(pub u32);

impl CompParam1 {
    pub const fn apb_data_width(self) -> u32 { get(self.0, 0, 2) }
    pub const fn max_speed_mode(self) -> u32 { get(self.0, 2, 2) }
    pub const fn hc_count_values(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn intr_io(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn has_dma(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn add_encoded_params(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn rx_buffer_depth(self) -> u32 { get(self.0, 8, 8) }
    pub const fn tx_buffer_depth(self) -> u32 { get(self.0, 16, 8) }
}

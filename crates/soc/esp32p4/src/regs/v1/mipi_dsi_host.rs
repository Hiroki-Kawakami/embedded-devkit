/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/mipi_dsi_host_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct MipiDsiHost {
    address: usize,
}

impl MipiDsiHost {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn version(self) -> Reg<Version, R> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn pwr_up(self) -> Reg<PwrUp, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn clkmgr_cfg(self) -> Reg<ClkmgrCfg, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn dpi_vcid(self) -> Reg<DpiVcid, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn dpi_color_coding(self) -> Reg<DpiColorCoding, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn dpi_cfg_pol(self) -> Reg<DpiCfgPol, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn dpi_lp_cmd_tim(self) -> Reg<DpiLpCmdTim, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn dbi_vcid(self) -> Reg<DbiVcid, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn dbi_cfg(self) -> Reg<DbiCfg, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn dbi_partitioning_en(self) -> Reg<DbiPartitioningEn, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn dbi_cmdsize(self) -> Reg<DbiCmdsize, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn pckhdl_cfg(self) -> Reg<PckhdlCfg, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn gen_vcid(self) -> Reg<GenVcid, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn mode_cfg(self) -> Reg<ModeCfg, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn vid_mode_cfg(self) -> Reg<VidModeCfg, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn vid_pkt_size(self) -> Reg<VidPktSize, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn vid_num_chunks(self) -> Reg<VidNumChunks, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn vid_null_size(self) -> Reg<VidNullSize, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn vid_hsa_time(self) -> Reg<VidHsaTime, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn vid_hbp_time(self) -> Reg<VidHbpTime, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn vid_hline_time(self) -> Reg<VidHlineTime, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn vid_vsa_lines(self) -> Reg<VidVsaLines, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn vid_vbp_lines(self) -> Reg<VidVbpLines, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn vid_vfp_lines(self) -> Reg<VidVfpLines, RW> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn vid_vactive_lines(self) -> Reg<VidVactiveLines, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn edpi_cmd_size(self) -> Reg<EdpiCmdSize, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn cmd_mode_cfg(self) -> Reg<CmdModeCfg, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn gen_hdr(self) -> Reg<GenHdr, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn gen_pld_data(self) -> Reg<GenPldData, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn cmd_pkt_status(self) -> Reg<CmdPktStatus, R> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn to_cnt_cfg(self) -> Reg<ToCntCfg, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn hs_rd_to_cnt(self) -> Reg<HsRdToCnt, RW> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn lp_rd_to_cnt(self) -> Reg<LpRdToCnt, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn hs_wr_to_cnt(self) -> Reg<HsWrToCnt, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn lp_wr_to_cnt(self) -> Reg<LpWrToCnt, RW> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn bta_to_cnt(self) -> Reg<BtaToCnt, RW> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn sdf_3d(self) -> Reg<Sdf3d, RW> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn lpclk_ctrl(self) -> Reg<LpclkCtrl, RW> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn phy_tmr_lpclk_cfg(self) -> Reg<PhyTmrLpclkCfg, RW> { unsafe { Reg::new(self.address + 0x98) } }
    pub const fn phy_tmr_cfg(self) -> Reg<PhyTmrCfg, RW> { unsafe { Reg::new(self.address + 0x9c) } }
    pub const fn phy_rstz(self) -> Reg<PhyRstz, RW> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn phy_if_cfg(self) -> Reg<PhyIfCfg, RW> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn phy_ulps_ctrl(self) -> Reg<PhyUlpsCtrl, RW> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn phy_tx_triggers(self) -> Reg<PhyTxTriggers, RW> { unsafe { Reg::new(self.address + 0xac) } }
    pub const fn phy_status(self) -> Reg<PhyStatus, R> { unsafe { Reg::new(self.address + 0xb0) } }
    pub const fn phy_tst_ctrl0(self) -> Reg<PhyTstCtrl0, RW> { unsafe { Reg::new(self.address + 0xb4) } }
    pub const fn phy_tst_ctrl1(self) -> Reg<PhyTstCtrl1, RW> { unsafe { Reg::new(self.address + 0xb8) } }
    pub const fn int_st0(self) -> Reg<IntSt0, R> { unsafe { Reg::new(self.address + 0xbc) } }
    pub const fn int_st1(self) -> Reg<IntSt1, R> { unsafe { Reg::new(self.address + 0xc0) } }
    pub const fn int_msk0(self) -> Reg<IntMsk0, RW> { unsafe { Reg::new(self.address + 0xc4) } }
    pub const fn int_msk1(self) -> Reg<IntMsk1, RW> { unsafe { Reg::new(self.address + 0xc8) } }
    pub const fn phy_cal(self) -> Reg<PhyCal, RW> { unsafe { Reg::new(self.address + 0xcc) } }
    pub const fn int_force0(self) -> Reg<IntForce0, RW> { unsafe { Reg::new(self.address + 0xd8) } }
    pub const fn int_force1(self) -> Reg<IntForce1, RW> { unsafe { Reg::new(self.address + 0xdc) } }
    pub const fn dsc_parameter(self) -> Reg<DscParameter, RW> { unsafe { Reg::new(self.address + 0xf0) } }
    pub const fn phy_tmr_rd_cfg(self) -> Reg<PhyTmrRdCfg, RW> { unsafe { Reg::new(self.address + 0xf4) } }
    pub const fn vid_shadow_ctrl(self) -> Reg<VidShadowCtrl, RW> { unsafe { Reg::new(self.address + 0x100) } }
    pub const fn dpi_vcid_act(self) -> Reg<DpiVcidAct, R> { unsafe { Reg::new(self.address + 0x10c) } }
    pub const fn dpi_color_coding_act(self) -> Reg<DpiColorCodingAct, R> { unsafe { Reg::new(self.address + 0x110) } }
    pub const fn dpi_lp_cmd_tim_act(self) -> Reg<DpiLpCmdTimAct, R> { unsafe { Reg::new(self.address + 0x118) } }
    pub const fn edpi_te_hw_cfg(self) -> Reg<EdpiTeHwCfg, RW> { unsafe { Reg::new(self.address + 0x11c) } }
    pub const fn vid_mode_cfg_act(self) -> Reg<VidModeCfgAct, R> { unsafe { Reg::new(self.address + 0x138) } }
    pub const fn vid_pkt_size_act(self) -> Reg<VidPktSizeAct, R> { unsafe { Reg::new(self.address + 0x13c) } }
    pub const fn vid_num_chunks_act(self) -> Reg<VidNumChunksAct, R> { unsafe { Reg::new(self.address + 0x140) } }
    pub const fn vid_null_size_act(self) -> Reg<VidNullSizeAct, R> { unsafe { Reg::new(self.address + 0x144) } }
    pub const fn vid_hsa_time_act(self) -> Reg<VidHsaTimeAct, R> { unsafe { Reg::new(self.address + 0x148) } }
    pub const fn vid_hbp_time_act(self) -> Reg<VidHbpTimeAct, R> { unsafe { Reg::new(self.address + 0x14c) } }
    pub const fn vid_hline_time_act(self) -> Reg<VidHlineTimeAct, R> { unsafe { Reg::new(self.address + 0x150) } }
    pub const fn vid_vsa_lines_act(self) -> Reg<VidVsaLinesAct, R> { unsafe { Reg::new(self.address + 0x154) } }
    pub const fn vid_vbp_lines_act(self) -> Reg<VidVbpLinesAct, R> { unsafe { Reg::new(self.address + 0x158) } }
    pub const fn vid_vfp_lines_act(self) -> Reg<VidVfpLinesAct, R> { unsafe { Reg::new(self.address + 0x15c) } }
    pub const fn vid_vactive_lines_act(self) -> Reg<VidVactiveLinesAct, R> { unsafe { Reg::new(self.address + 0x160) } }
    pub const fn vid_pkt_status(self) -> Reg<VidPktStatus, R> { unsafe { Reg::new(self.address + 0x168) } }
    pub const fn sdf_3d_act(self) -> Reg<Sdf3dAct, R> { unsafe { Reg::new(self.address + 0x190) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Version(pub u32);

impl Version {
    pub const fn version(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PwrUp(pub u32);

impl PwrUp {
    pub const fn shutdownz(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_shutdownz(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkmgrCfg(pub u32);

impl ClkmgrCfg {
    pub const fn tx_esc_clk_division(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_tx_esc_clk_division(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn to_clk_division(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_to_clk_division(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpiVcid(pub u32);

impl DpiVcid {
    pub const fn dpi_vcid(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_dpi_vcid(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpiColorCoding(pub u32);

impl DpiColorCoding {
    pub const fn dpi_color_coding(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_dpi_color_coding(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn loosely18_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_loosely18_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpiCfgPol(pub u32);

impl DpiCfgPol {
    pub const fn dataen_active_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dataen_active_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn vsync_active_low(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_vsync_active_low(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn hsync_active_low(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_hsync_active_low(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn shutd_active_low(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_shutd_active_low(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn colorm_active_low(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_colorm_active_low(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpiLpCmdTim(pub u32);

impl DpiLpCmdTim {
    pub const fn invact_lpcmd_time(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_invact_lpcmd_time(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn outvact_lpcmd_time(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_outvact_lpcmd_time(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DbiVcid(pub u32);

impl DbiVcid {
    pub const fn dbi_vcid(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_dbi_vcid(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DbiCfg(pub u32);

impl DbiCfg {
    pub const fn in_dbi_conf(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_in_dbi_conf(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn out_dbi_conf(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_out_dbi_conf(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn lut_size_conf(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_lut_size_conf(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DbiPartitioningEn(pub u32);

impl DbiPartitioningEn {
    pub const fn partitioning_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_partitioning_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DbiCmdsize(pub u32);

impl DbiCmdsize {
    pub const fn wr_cmd_size(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_wr_cmd_size(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn allowed_cmd_size(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_allowed_cmd_size(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PckhdlCfg(pub u32);

impl PckhdlCfg {
    pub const fn eotp_tx_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_eotp_tx_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn eotp_rx_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_eotp_rx_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn bta_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_bta_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ecc_rx_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ecc_rx_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn crc_rx_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_crc_rx_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn eotp_tx_lp_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_eotp_tx_lp_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GenVcid(pub u32);

impl GenVcid {
    pub const fn gen_vcid_rx(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_gen_vcid_rx(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn gen_vcid_tear_auto(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_gen_vcid_tear_auto(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn gen_vcid_tx_auto(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_gen_vcid_tx_auto(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ModeCfg(pub u32);

impl ModeCfg {
    pub const fn cmd_video_mode(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cmd_video_mode(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidModeCfg(pub u32);

impl VidModeCfg {
    pub const fn vid_mode_type(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_vid_mode_type(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn lp_vsa_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_lp_vsa_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn lp_vbp_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_lp_vbp_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn lp_vfp_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_lp_vfp_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn lp_vact_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_lp_vact_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn lp_hbp_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_lp_hbp_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn lp_hfp_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_lp_hfp_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn frame_bta_ack_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_frame_bta_ack_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn lp_cmd_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_lp_cmd_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn vpg_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_vpg_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn vpg_mode(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_vpg_mode(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn vpg_orientation(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_vpg_orientation(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidPktSize(pub u32);

impl VidPktSize {
    pub const fn vid_pkt_size(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_vid_pkt_size(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidNumChunks(pub u32);

impl VidNumChunks {
    pub const fn vid_num_chunks(self) -> u32 { get(self.0, 0, 13) }
    pub const fn set_vid_num_chunks(&mut self, value: u32) { set(&mut self.0, 0, 13, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidNullSize(pub u32);

impl VidNullSize {
    pub const fn vid_null_size(self) -> u32 { get(self.0, 0, 13) }
    pub const fn set_vid_null_size(&mut self, value: u32) { set(&mut self.0, 0, 13, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidHsaTime(pub u32);

impl VidHsaTime {
    pub const fn vid_hsa_time(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_vid_hsa_time(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidHbpTime(pub u32);

impl VidHbpTime {
    pub const fn vid_hbp_time(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_vid_hbp_time(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidHlineTime(pub u32);

impl VidHlineTime {
    pub const fn vid_hline_time(self) -> u32 { get(self.0, 0, 15) }
    pub const fn set_vid_hline_time(&mut self, value: u32) { set(&mut self.0, 0, 15, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidVsaLines(pub u32);

impl VidVsaLines {
    pub const fn vsa_lines(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_vsa_lines(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidVbpLines(pub u32);

impl VidVbpLines {
    pub const fn vbp_lines(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_vbp_lines(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidVfpLines(pub u32);

impl VidVfpLines {
    pub const fn vfp_lines(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_vfp_lines(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidVactiveLines(pub u32);

impl VidVactiveLines {
    pub const fn v_active_lines(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_v_active_lines(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EdpiCmdSize(pub u32);

impl EdpiCmdSize {
    pub const fn edpi_allowed_cmd_size(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_edpi_allowed_cmd_size(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CmdModeCfg(pub u32);

impl CmdModeCfg {
    pub const fn tear_fx_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tear_fx_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ack_rqst_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ack_rqst_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gen_sw_0p_tx(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_gen_sw_0p_tx(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gen_sw_1p_tx(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gen_sw_1p_tx(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn gen_sw_2p_tx(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gen_sw_2p_tx(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gen_sr_0p_tx(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_gen_sr_0p_tx(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn gen_sr_1p_tx(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_gen_sr_1p_tx(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn gen_sr_2p_tx(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gen_sr_2p_tx(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gen_lw_tx(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_gen_lw_tx(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn dcs_sw_0p_tx(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_dcs_sw_0p_tx(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn dcs_sw_1p_tx(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_dcs_sw_1p_tx(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn dcs_sr_0p_tx(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_dcs_sr_0p_tx(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn dcs_lw_tx(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_dcs_lw_tx(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn max_rd_pkt_size(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_max_rd_pkt_size(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GenHdr(pub u32);

impl GenHdr {
    pub const fn gen_dt(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_gen_dt(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn gen_vc(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_gen_vc(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn gen_wc_lsbyte(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_gen_wc_lsbyte(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn gen_wc_msbyte(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_gen_wc_msbyte(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GenPldData(pub u32);

impl GenPldData {
    pub const fn gen_pld_b1(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_gen_pld_b1(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn gen_pld_b2(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_gen_pld_b2(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn gen_pld_b3(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_gen_pld_b3(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn gen_pld_b4(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_gen_pld_b4(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CmdPktStatus(pub u32);

impl CmdPktStatus {
    pub const fn gen_cmd_empty(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn gen_cmd_full(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn gen_pld_w_empty(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn gen_pld_w_full(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn gen_pld_r_empty(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn gen_pld_r_full(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn gen_rd_cmd_busy(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gen_buff_cmd_empty(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn gen_buff_cmd_full(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn gen_buff_pld_empty(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn gen_buff_pld_full(self) -> bool { get(self.0, 19, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ToCntCfg(pub u32);

impl ToCntCfg {
    pub const fn lprx_to_cnt(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_lprx_to_cnt(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn hstx_to_cnt(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_hstx_to_cnt(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HsRdToCnt(pub u32);

impl HsRdToCnt {
    pub const fn hs_rd_to_cnt(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_hs_rd_to_cnt(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpRdToCnt(pub u32);

impl LpRdToCnt {
    pub const fn lp_rd_to_cnt(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_lp_rd_to_cnt(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HsWrToCnt(pub u32);

impl HsWrToCnt {
    pub const fn hs_wr_to_cnt(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_hs_wr_to_cnt(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpWrToCnt(pub u32);

impl LpWrToCnt {
    pub const fn lp_wr_to_cnt(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_lp_wr_to_cnt(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BtaToCnt(pub u32);

impl BtaToCnt {
    pub const fn bta_to_cnt(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_bta_to_cnt(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Sdf3d(pub u32);

impl Sdf3d {
    pub const fn mode_3d(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_mode_3d(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn format_3d(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_format_3d(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn second_vsync(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_second_vsync(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn right_first(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_right_first(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn send_3d_cfg(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_send_3d_cfg(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpclkCtrl(pub u32);

impl LpclkCtrl {
    pub const fn phy_txrequestclkhs(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_phy_txrequestclkhs(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn auto_clklane_ctrl(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_auto_clklane_ctrl(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhyTmrLpclkCfg(pub u32);

impl PhyTmrLpclkCfg {
    pub const fn phy_clklp2hs_time(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_phy_clklp2hs_time(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
    pub const fn phy_clkhs2lp_time(self) -> u32 { get(self.0, 16, 10) }
    pub const fn set_phy_clkhs2lp_time(&mut self, value: u32) { set(&mut self.0, 16, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhyTmrCfg(pub u32);

impl PhyTmrCfg {
    pub const fn phy_lp2hs_time(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_phy_lp2hs_time(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
    pub const fn phy_hs2lp_time(self) -> u32 { get(self.0, 16, 10) }
    pub const fn set_phy_hs2lp_time(&mut self, value: u32) { set(&mut self.0, 16, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhyRstz(pub u32);

impl PhyRstz {
    pub const fn phy_shutdownz(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_phy_shutdownz(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn phy_rstz(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_phy_rstz(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn phy_enableclk(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_phy_enableclk(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn phy_forcepll(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_phy_forcepll(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhyIfCfg(pub u32);

impl PhyIfCfg {
    pub const fn n_lanes(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_n_lanes(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn phy_stop_wait_time(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_phy_stop_wait_time(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhyUlpsCtrl(pub u32);

impl PhyUlpsCtrl {
    pub const fn phy_txrequlpsclk(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_phy_txrequlpsclk(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn phy_txexitulpsclk(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_phy_txexitulpsclk(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn phy_txrequlpslan(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_phy_txrequlpslan(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn phy_txexitulpslan(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_phy_txexitulpslan(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhyTxTriggers(pub u32);

impl PhyTxTriggers {
    pub const fn phy_tx_triggers(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_phy_tx_triggers(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhyStatus(pub u32);

impl PhyStatus {
    pub const fn phy_lock(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn phy_direction(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn phy_stopstateclklane(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn phy_ulpsactivenotclk(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn phy_stopstate0lane(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn phy_ulpsactivenot0lane(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn phy_rxulpsesc0lane(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn phy_stopstate1lane(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn phy_ulpsactivenot1lane(self) -> bool { get(self.0, 8, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhyTstCtrl0(pub u32);

impl PhyTstCtrl0 {
    pub const fn phy_testclr(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_phy_testclr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn phy_testclk(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_phy_testclk(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhyTstCtrl1(pub u32);

impl PhyTstCtrl1 {
    pub const fn phy_testdin(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_phy_testdin(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn pht_testdout(self) -> u32 { get(self.0, 8, 8) }
    pub const fn phy_testen(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_phy_testen(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt0(pub u32);

impl IntSt0 {
    pub const fn ack_with_err_0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn ack_with_err_1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn ack_with_err_2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn ack_with_err_3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn ack_with_err_4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn ack_with_err_5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn ack_with_err_6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn ack_with_err_7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn ack_with_err_8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn ack_with_err_9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn ack_with_err_10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn ack_with_err_11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn ack_with_err_12(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn ack_with_err_13(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn ack_with_err_14(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn ack_with_err_15(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn dphy_errors_0(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn dphy_errors_1(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn dphy_errors_2(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn dphy_errors_3(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn dphy_errors_4(self) -> bool { get(self.0, 20, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt1(pub u32);

impl IntSt1 {
    pub const fn to_hs_tx(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn to_lp_rx(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn ecc_single_err(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn ecc_milti_err(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn crc_err(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn pkt_size_err(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn eopt_err(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn dpi_pld_wr_err(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn gen_cmd_wr_err(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn gen_pld_wr_err(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn gen_pld_send_err(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn gen_pld_rd_err(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn gen_pld_recev_err(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn dpi_buff_pld_under(self) -> bool { get(self.0, 19, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntMsk0(pub u32);

impl IntMsk0 {
    pub const fn mask_ack_with_err_0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mask_ack_with_err_0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mask_ack_with_err_1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mask_ack_with_err_1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mask_ack_with_err_2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mask_ack_with_err_2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn mask_ack_with_err_3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_mask_ack_with_err_3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mask_ack_with_err_4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_mask_ack_with_err_4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn mask_ack_with_err_5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_mask_ack_with_err_5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn mask_ack_with_err_6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_mask_ack_with_err_6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn mask_ack_with_err_7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_mask_ack_with_err_7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn mask_ack_with_err_8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_mask_ack_with_err_8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn mask_ack_with_err_9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_mask_ack_with_err_9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn mask_ack_with_err_10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_mask_ack_with_err_10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn mask_ack_with_err_11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_mask_ack_with_err_11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn mask_ack_with_err_12(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_mask_ack_with_err_12(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn mask_ack_with_err_13(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_mask_ack_with_err_13(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn mask_ack_with_err_14(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_mask_ack_with_err_14(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn mask_ack_with_err_15(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_mask_ack_with_err_15(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn mask_dphy_errors_0(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_mask_dphy_errors_0(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn mask_dphy_errors_1(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_mask_dphy_errors_1(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn mask_dphy_errors_2(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_mask_dphy_errors_2(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn mask_dphy_errors_3(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_mask_dphy_errors_3(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn mask_dphy_errors_4(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_mask_dphy_errors_4(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntMsk1(pub u32);

impl IntMsk1 {
    pub const fn mask_to_hs_tx(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mask_to_hs_tx(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mask_to_lp_rx(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mask_to_lp_rx(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mask_ecc_single_err(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mask_ecc_single_err(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn mask_ecc_milti_err(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_mask_ecc_milti_err(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mask_crc_err(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_mask_crc_err(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn mask_pkt_size_err(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_mask_pkt_size_err(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn mask_eopt_err(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_mask_eopt_err(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn mask_dpi_pld_wr_err(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_mask_dpi_pld_wr_err(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn mask_gen_cmd_wr_err(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_mask_gen_cmd_wr_err(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn mask_gen_pld_wr_err(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_mask_gen_pld_wr_err(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn mask_gen_pld_send_err(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_mask_gen_pld_send_err(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn mask_gen_pld_rd_err(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_mask_gen_pld_rd_err(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn mask_gen_pld_recev_err(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_mask_gen_pld_recev_err(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn mask_dpi_buff_pld_under(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_mask_dpi_buff_pld_under(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhyCal(pub u32);

impl PhyCal {
    pub const fn txskewcalhs(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_txskewcalhs(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntForce0(pub u32);

impl IntForce0 {
    pub const fn force_ack_with_err_0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_ack_with_err_0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn force_ack_with_err_1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_force_ack_with_err_1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn force_ack_with_err_2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_force_ack_with_err_2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn force_ack_with_err_3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_force_ack_with_err_3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn force_ack_with_err_4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_force_ack_with_err_4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn force_ack_with_err_5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_force_ack_with_err_5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn force_ack_with_err_6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_force_ack_with_err_6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn force_ack_with_err_7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_force_ack_with_err_7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn force_ack_with_err_8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_force_ack_with_err_8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn force_ack_with_err_9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_force_ack_with_err_9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn force_ack_with_err_10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_force_ack_with_err_10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn force_ack_with_err_11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_force_ack_with_err_11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn force_ack_with_err_12(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_force_ack_with_err_12(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn force_ack_with_err_13(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_force_ack_with_err_13(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn force_ack_with_err_14(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_force_ack_with_err_14(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn force_ack_with_err_15(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_force_ack_with_err_15(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn force_dphy_errors_0(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_force_dphy_errors_0(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn force_dphy_errors_1(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_force_dphy_errors_1(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn force_dphy_errors_2(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_force_dphy_errors_2(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn force_dphy_errors_3(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_force_dphy_errors_3(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn force_dphy_errors_4(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_force_dphy_errors_4(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntForce1(pub u32);

impl IntForce1 {
    pub const fn force_to_hs_tx(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_to_hs_tx(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn force_to_lp_rx(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_force_to_lp_rx(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn force_ecc_single_err(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_force_ecc_single_err(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn force_ecc_milti_err(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_force_ecc_milti_err(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn force_crc_err(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_force_crc_err(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn force_pkt_size_err(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_force_pkt_size_err(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn force_eopt_err(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_force_eopt_err(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn force_dpi_pld_wr_err(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_force_dpi_pld_wr_err(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn force_gen_cmd_wr_err(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_force_gen_cmd_wr_err(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn force_gen_pld_wr_err(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_force_gen_pld_wr_err(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn force_gen_pld_send_err(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_force_gen_pld_send_err(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn force_gen_pld_rd_err(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_force_gen_pld_rd_err(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn force_gen_pld_recev_err(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_force_gen_pld_recev_err(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn force_dpi_buff_pld_under(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_force_dpi_buff_pld_under(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DscParameter(pub u32);

impl DscParameter {
    pub const fn compression_mode(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_compression_mode(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn compress_algo(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_compress_algo(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn pps_sel(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_pps_sel(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhyTmrRdCfg(pub u32);

impl PhyTmrRdCfg {
    pub const fn max_rd_time(self) -> u32 { get(self.0, 0, 15) }
    pub const fn set_max_rd_time(&mut self, value: u32) { set(&mut self.0, 0, 15, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidShadowCtrl(pub u32);

impl VidShadowCtrl {
    pub const fn vid_shadow_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_vid_shadow_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn vid_shadow_req(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_vid_shadow_req(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn vid_shadow_pin_req(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_vid_shadow_pin_req(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpiVcidAct(pub u32);

impl DpiVcidAct {
    pub const fn dpi_vcid_act(self) -> u32 { get(self.0, 0, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpiColorCodingAct(pub u32);

impl DpiColorCodingAct {
    pub const fn dpi_color_coding_act(self) -> u32 { get(self.0, 0, 4) }
    pub const fn loosely18_en_act(self) -> bool { get(self.0, 8, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpiLpCmdTimAct(pub u32);

impl DpiLpCmdTimAct {
    pub const fn invact_lpcmd_time_act(self) -> u32 { get(self.0, 0, 8) }
    pub const fn outvact_lpcmd_time_act(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EdpiTeHwCfg(pub u32);

impl EdpiTeHwCfg {
    pub const fn hw_tear_effect_on(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_hw_tear_effect_on(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn hw_tear_effect_gen(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_hw_tear_effect_gen(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn hw_set_scan_line(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_hw_set_scan_line(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn scan_line_parameter(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_scan_line_parameter(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidModeCfgAct(pub u32);

impl VidModeCfgAct {
    pub const fn vid_mode_type_act(self) -> u32 { get(self.0, 0, 2) }
    pub const fn lp_vsa_en_act(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn lp_vbp_en_act(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn lp_vfp_en_act(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn lp_vact_en_act(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn lp_hbp_en_act(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn lp_hfp_en_act(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn frame_bta_ack_en_act(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn lp_cmd_en_act(self) -> bool { get(self.0, 9, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidPktSizeAct(pub u32);

impl VidPktSizeAct {
    pub const fn vid_pkt_size_act(self) -> u32 { get(self.0, 0, 14) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidNumChunksAct(pub u32);

impl VidNumChunksAct {
    pub const fn vid_num_chunks_act(self) -> u32 { get(self.0, 0, 13) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidNullSizeAct(pub u32);

impl VidNullSizeAct {
    pub const fn vid_null_size_act(self) -> u32 { get(self.0, 0, 13) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidHsaTimeAct(pub u32);

impl VidHsaTimeAct {
    pub const fn vid_hsa_time_act(self) -> u32 { get(self.0, 0, 12) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidHbpTimeAct(pub u32);

impl VidHbpTimeAct {
    pub const fn vid_hbp_time_act(self) -> u32 { get(self.0, 0, 12) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidHlineTimeAct(pub u32);

impl VidHlineTimeAct {
    pub const fn vid_hline_time_act(self) -> u32 { get(self.0, 0, 15) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidVsaLinesAct(pub u32);

impl VidVsaLinesAct {
    pub const fn vsa_lines_act(self) -> u32 { get(self.0, 0, 10) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidVbpLinesAct(pub u32);

impl VidVbpLinesAct {
    pub const fn vbp_lines_act(self) -> u32 { get(self.0, 0, 10) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidVfpLinesAct(pub u32);

impl VidVfpLinesAct {
    pub const fn vfp_lines_act(self) -> u32 { get(self.0, 0, 10) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidVactiveLinesAct(pub u32);

impl VidVactiveLinesAct {
    pub const fn v_active_lines_act(self) -> u32 { get(self.0, 0, 14) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VidPktStatus(pub u32);

impl VidPktStatus {
    pub const fn dpi_cmd_w_empty(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn dpi_cmd_w_full(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn dpi_pld_w_empty(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn dpi_pld_w_full(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn dpi_buff_pld_empty(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn dpi_buff_pld_full(self) -> bool { get(self.0, 17, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Sdf3dAct(pub u32);

impl Sdf3dAct {
    pub const fn mode_3d_act(self) -> u32 { get(self.0, 0, 2) }
    pub const fn format_3d_act(self) -> u32 { get(self.0, 2, 2) }
    pub const fn second_vsync_act(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn right_first_act(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn send_3d_cfg_act(self) -> bool { get(self.0, 16, 1) != 0 }
}

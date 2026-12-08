/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/mipi_dsi_bridge_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct MipiDsiBridge {
    address: usize,
}

impl MipiDsiBridge {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn clk_en(self) -> Reg<ClkEn, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn en(self) -> Reg<En, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn dma_req_cfg(self) -> Reg<DmaReqCfg, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn raw_num_cfg(self) -> Reg<RawNumCfg, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn raw_buf_credit_ctl(self) -> Reg<RawBufCreditCtl, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn fifo_flow_status(self) -> Reg<FifoFlowStatus, R> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn pixel_type(self) -> Reg<PixelType, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn dma_block_interval(self) -> Reg<DmaBlockInterval, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn dma_req_interval(self) -> Reg<DmaReqInterval, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn dpi_lcd_ctl(self) -> Reg<DpiLcdCtl, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn dpi_rsv_dpi_data(self) -> Reg<DpiRsvDpiData, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn dpi_v_cfg0(self) -> Reg<DpiVCfg0, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn dpi_v_cfg1(self) -> Reg<DpiVCfg1, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn dpi_h_cfg0(self) -> Reg<DpiHCfg0, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn dpi_h_cfg1(self) -> Reg<DpiHCfg1, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn dpi_misc_config(self) -> Reg<DpiMiscConfig, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn dpi_config_update(self) -> Reg<DpiConfigUpdate, W> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn host_bist_ctl(self) -> Reg<HostBistCtl, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn host_trigger_rev(self) -> Reg<HostTriggerRev, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn blk_raw_num_cfg(self) -> Reg<BlkRawNumCfg, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn dma_frame_interval(self) -> Reg<DmaFrameInterval, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn mem_aux_ctrl(self) -> Reg<MemAuxCtrl, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn rdn_eco_cs(self) -> Reg<RdnEcoCs, RW> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn rdn_eco_low(self) -> Reg<RdnEcoLow, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn rdn_eco_high(self) -> Reg<RdnEcoHigh, RW> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn host_ctrl(self) -> Reg<HostCtrl, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn mem_clk_ctrl(self) -> Reg<MemClkCtrl, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn dma_flow_ctrl(self) -> Reg<DmaFlowCtrl, RW> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn raw_buf_almost_empty_thrd(self) -> Reg<RawBufAlmostEmptyThrd, RW> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn yuv_cfg(self) -> Reg<YuvCfg, RW> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn phy_lp_loopback_ctrl(self) -> Reg<PhyLpLoopbackCtrl, RW> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn phy_hs_loopback_ctrl(self) -> Reg<PhyHsLoopbackCtrl, RW> { unsafe { Reg::new(self.address + 0x98) } }
    pub const fn phy_loopback_cnt(self) -> Reg<PhyLoopbackCnt, RW> { unsafe { Reg::new(self.address + 0x9c) } }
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
pub struct En(pub u32);

impl En {
    pub const fn dsi_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dsi_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaReqCfg(pub u32);

impl DmaReqCfg {
    pub const fn dma_burst_len(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_dma_burst_len(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RawNumCfg(pub u32);

impl RawNumCfg {
    pub const fn raw_num_total(self) -> u32 { get(self.0, 0, 22) }
    pub const fn set_raw_num_total(&mut self, value: u32) { set(&mut self.0, 0, 22, value) }
    pub const fn unalign_64bit_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_unalign_64bit_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_raw_num_total_set(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RawBufCreditCtl(pub u32);

impl RawBufCreditCtl {
    pub const fn credit_thrd(self) -> u32 { get(self.0, 0, 15) }
    pub const fn set_credit_thrd(&mut self, value: u32) { set(&mut self.0, 0, 15, value) }
    pub const fn credit_burst_thrd(self) -> u32 { get(self.0, 16, 15) }
    pub const fn set_credit_burst_thrd(&mut self, value: u32) { set(&mut self.0, 16, 15, value) }
    pub const fn credit_reset(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_credit_reset(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FifoFlowStatus(pub u32);

impl FifoFlowStatus {
    pub const fn raw_buf_depth(self) -> u32 { get(self.0, 0, 14) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PixelType(pub u32);

impl PixelType {
    pub const fn raw_type(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_raw_type(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn dpi_config(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_dpi_config(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn data_in_type(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_data_in_type(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaBlockInterval(pub u32);

impl DmaBlockInterval {
    pub const fn dma_block_slot(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_dma_block_slot(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
    pub const fn dma_block_interval(self) -> u32 { get(self.0, 10, 18) }
    pub const fn set_dma_block_interval(&mut self, value: u32) { set(&mut self.0, 10, 18, value) }
    pub const fn raw_num_total_auto_reload(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_raw_num_total_auto_reload(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn dma_block_interval_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_dma_block_interval_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaReqInterval(pub u32);

impl DmaReqInterval {
    pub const fn dma_req_interval(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_dma_req_interval(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpiLcdCtl(pub u32);

impl DpiLcdCtl {
    pub const fn dpishutdn(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dpishutdn(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn dpicolorm(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_dpicolorm(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn dpiupdatecfg(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_dpiupdatecfg(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpiRsvDpiData(pub u32);

impl DpiRsvDpiData {
    pub const fn dpi_rsv_data(self) -> u32 { get(self.0, 0, 30) }
    pub const fn set_dpi_rsv_data(&mut self, value: u32) { set(&mut self.0, 0, 30, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpiVCfg0(pub u32);

impl DpiVCfg0 {
    pub const fn vtotal(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_vtotal(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn vdisp(self) -> u32 { get(self.0, 16, 12) }
    pub const fn set_vdisp(&mut self, value: u32) { set(&mut self.0, 16, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpiVCfg1(pub u32);

impl DpiVCfg1 {
    pub const fn vbank(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_vbank(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn vsync(self) -> u32 { get(self.0, 16, 12) }
    pub const fn set_vsync(&mut self, value: u32) { set(&mut self.0, 16, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpiHCfg0(pub u32);

impl DpiHCfg0 {
    pub const fn htotal(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_htotal(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn hdisp(self) -> u32 { get(self.0, 16, 12) }
    pub const fn set_hdisp(&mut self, value: u32) { set(&mut self.0, 16, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpiHCfg1(pub u32);

impl DpiHCfg1 {
    pub const fn hbank(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_hbank(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn hsync(self) -> u32 { get(self.0, 16, 12) }
    pub const fn set_hsync(&mut self, value: u32) { set(&mut self.0, 16, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpiMiscConfig(pub u32);

impl DpiMiscConfig {
    pub const fn dpi_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dpi_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn fifo_underrun_discard_vcnt(self) -> u32 { get(self.0, 4, 12) }
    pub const fn set_fifo_underrun_discard_vcnt(&mut self, value: u32) { set(&mut self.0, 4, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpiConfigUpdate(pub u32);

impl DpiConfigUpdate {
    pub const fn set_dpi_config_update(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn underrun_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_underrun_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_underrun_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn underrun_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_underrun_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn underrun_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HostBistCtl(pub u32);

impl HostBistCtl {
    pub const fn bistok(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn biston(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_biston(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HostTriggerRev(pub u32);

impl HostTriggerRev {
    pub const fn tx_trigger_rev_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tx_trigger_rev_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rx_trigger_rev_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rx_trigger_rev_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BlkRawNumCfg(pub u32);

impl BlkRawNumCfg {
    pub const fn blk_raw_num_total(self) -> u32 { get(self.0, 0, 22) }
    pub const fn set_blk_raw_num_total(&mut self, value: u32) { set(&mut self.0, 0, 22, value) }
    pub const fn set_blk_raw_num_total_set(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaFrameInterval(pub u32);

impl DmaFrameInterval {
    pub const fn dma_frame_slot(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_dma_frame_slot(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
    pub const fn dma_frame_interval(self) -> u32 { get(self.0, 10, 18) }
    pub const fn set_dma_frame_interval(&mut self, value: u32) { set(&mut self.0, 10, 18, value) }
    pub const fn dma_multiblk_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_dma_multiblk_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn dma_frame_interval_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_dma_frame_interval_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MemAuxCtrl(pub u32);

impl MemAuxCtrl {
    pub const fn dsi_mem_aux_ctrl(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_dsi_mem_aux_ctrl(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdnEcoCs(pub u32);

impl RdnEcoCs {
    pub const fn rdn_eco_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rdn_eco_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rdn_eco_result(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdnEcoLow(pub u32);

impl RdnEcoLow {
    pub const fn rdn_eco_low(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rdn_eco_low(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdnEcoHigh(pub u32);

impl RdnEcoHigh {
    pub const fn rdn_eco_high(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rdn_eco_high(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HostCtrl(pub u32);

impl HostCtrl {
    pub const fn dsi_cfg_ref_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dsi_cfg_ref_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MemClkCtrl(pub u32);

impl MemClkCtrl {
    pub const fn dsi_bridge_mem_clk_force_on(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dsi_bridge_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn dsi_mem_clk_force_on(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_dsi_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaFlowCtrl(pub u32);

impl DmaFlowCtrl {
    pub const fn dsi_dma_flow_controller(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dsi_dma_flow_controller(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn dma_flow_multiblk_num(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_dma_flow_multiblk_num(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RawBufAlmostEmptyThrd(pub u32);

impl RawBufAlmostEmptyThrd {
    pub const fn dsi_raw_buf_almost_empty_thrd(self) -> u32 { get(self.0, 0, 11) }
    pub const fn set_dsi_raw_buf_almost_empty_thrd(&mut self, value: u32) { set(&mut self.0, 0, 11, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct YuvCfg(pub u32);

impl YuvCfg {
    pub const fn protocal(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_protocal(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn yuv_pix_endian(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_yuv_pix_endian(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn yuv422_format(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_yuv422_format(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhyLpLoopbackCtrl(pub u32);

impl PhyLpLoopbackCtrl {
    pub const fn phy_lp_txdataesc_1(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_phy_lp_txdataesc_1(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn phy_lp_txrequestesc_1(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_phy_lp_txrequestesc_1(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn phy_lp_txvalidesc_1(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_phy_lp_txvalidesc_1(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn phy_lp_txlpdtesc_1(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_phy_lp_txlpdtesc_1(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn phy_lp_basedir_1(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_phy_lp_basedir_1(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn phy_lp_txdataesc_0(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_phy_lp_txdataesc_0(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn phy_lp_txrequestesc_0(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_phy_lp_txrequestesc_0(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn phy_lp_txvalidesc_0(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_phy_lp_txvalidesc_0(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn phy_lp_txlpdtesc_0(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_phy_lp_txlpdtesc_0(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn phy_lp_basedir_0(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_phy_lp_basedir_0(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_phy_lp_loopback_check(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn phy_lp_loopback_check_done(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn phy_lp_loopback_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_phy_lp_loopback_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn phy_lp_loopback_ok(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhyHsLoopbackCtrl(pub u32);

impl PhyHsLoopbackCtrl {
    pub const fn phy_hs_txdatahs_1(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_phy_hs_txdatahs_1(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn phy_hs_txrequestdatahs_1(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_phy_hs_txrequestdatahs_1(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn phy_hs_basedir_1(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_phy_hs_basedir_1(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn phy_hs_txdatahs_0(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_phy_hs_txdatahs_0(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn phy_hs_txrequestdatahs_0(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_phy_hs_txrequestdatahs_0(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn phy_hs_basedir_0(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_phy_hs_basedir_0(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn phy_hs_txrequesthsclk(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_phy_hs_txrequesthsclk(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_phy_hs_loopback_check(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn phy_hs_loopback_check_done(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn phy_hs_loopback_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_phy_hs_loopback_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn phy_hs_loopback_ok(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhyLoopbackCnt(pub u32);

impl PhyLoopbackCnt {
    pub const fn phy_hs_check_cnt_th(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_phy_hs_check_cnt_th(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn phy_lp_check_cnt_th(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_phy_lp_check_cnt_th(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

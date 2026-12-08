/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/isp_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Isp {
    address: usize,
}

impl Isp {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn ver_date(self) -> Reg<VerDate, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn clk_en(self) -> Reg<ClkEn, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn cntl(self) -> Reg<Cntl, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn hsync_cnt(self) -> Reg<HsyncCnt, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn frame_cfg(self) -> Reg<FrameCfg, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn ccm_coef0(self) -> Reg<CcmCoef0, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn ccm_coef1(self) -> Reg<CcmCoef1, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn ccm_coef3(self) -> Reg<CcmCoef3, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn ccm_coef4(self) -> Reg<CcmCoef4, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn ccm_coef5(self) -> Reg<CcmCoef5, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn bf_matrix_ctrl(self) -> Reg<BfMatrixCtrl, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn bf_sigma(self) -> Reg<BfSigma, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn bf_gau0(self) -> Reg<BfGau0, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn bf_gau1(self) -> Reg<BfGau1, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn dpc_ctrl(self) -> Reg<DpcCtrl, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn dpc_conf(self) -> Reg<DpcConf, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn dpc_matrix_ctrl(self) -> Reg<DpcMatrixCtrl, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn dpc_deadpix_cnt(self) -> Reg<DpcDeadpixCnt, R> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn lut_cmd(self) -> Reg<LutCmd, W> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn lut_wdata(self) -> Reg<LutWdata, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn lut_rdata(self) -> Reg<LutRdata, R> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn lsc_tablesize(self) -> Reg<LscTablesize, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn demosaic_matrix_ctrl(self) -> Reg<DemosaicMatrixCtrl, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn demosaic_grad_ratio(self) -> Reg<DemosaicGradRatio, RW> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn median_matrix_ctrl(self) -> Reg<MedianMatrixCtrl, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn gamma_ctrl(self) -> Reg<GammaCtrl, RW> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn gamma_ry1(self) -> Reg<GammaRy1, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn gamma_ry2(self) -> Reg<GammaRy2, RW> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn gamma_ry3(self) -> Reg<GammaRy3, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn gamma_ry4(self) -> Reg<GammaRy4, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn gamma_gy1(self) -> Reg<GammaGy1, RW> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn gamma_gy2(self) -> Reg<GammaGy2, RW> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn gamma_gy3(self) -> Reg<GammaGy3, RW> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn gamma_gy4(self) -> Reg<GammaGy4, RW> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn gamma_by1(self) -> Reg<GammaBy1, RW> { unsafe { Reg::new(self.address + 0x98) } }
    pub const fn gamma_by2(self) -> Reg<GammaBy2, RW> { unsafe { Reg::new(self.address + 0x9c) } }
    pub const fn gamma_by3(self) -> Reg<GammaBy3, RW> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn gamma_by4(self) -> Reg<GammaBy4, RW> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn gamma_rx1(self) -> Reg<GammaRx1, RW> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn gamma_rx2(self) -> Reg<GammaRx2, RW> { unsafe { Reg::new(self.address + 0xac) } }
    pub const fn gamma_gx1(self) -> Reg<GammaGx1, RW> { unsafe { Reg::new(self.address + 0xb0) } }
    pub const fn gamma_gx2(self) -> Reg<GammaGx2, RW> { unsafe { Reg::new(self.address + 0xb4) } }
    pub const fn gamma_bx1(self) -> Reg<GammaBx1, RW> { unsafe { Reg::new(self.address + 0xb8) } }
    pub const fn gamma_bx2(self) -> Reg<GammaBx2, RW> { unsafe { Reg::new(self.address + 0xbc) } }
    pub const fn ae_ctrl(self) -> Reg<AeCtrl, RW> { unsafe { Reg::new(self.address + 0xc0) } }
    pub const fn ae_monitor(self) -> Reg<AeMonitor, RW> { unsafe { Reg::new(self.address + 0xc4) } }
    pub const fn ae_bx(self) -> Reg<AeBx, RW> { unsafe { Reg::new(self.address + 0xc8) } }
    pub const fn ae_by(self) -> Reg<AeBy, RW> { unsafe { Reg::new(self.address + 0xcc) } }
    pub const fn ae_winpixnum(self) -> Reg<AeWinpixnum, RW> { unsafe { Reg::new(self.address + 0xd0) } }
    pub const fn ae_win_reciprocal(self) -> Reg<AeWinReciprocal, RW> { unsafe { Reg::new(self.address + 0xd4) } }
    pub const fn ae_block_mean_0(self) -> Reg<AeBlockMean0, R> { unsafe { Reg::new(self.address + 0xd8) } }
    pub const fn ae_block_mean_1(self) -> Reg<AeBlockMean1, R> { unsafe { Reg::new(self.address + 0xdc) } }
    pub const fn ae_block_mean_2(self) -> Reg<AeBlockMean2, R> { unsafe { Reg::new(self.address + 0xe0) } }
    pub const fn ae_block_mean_3(self) -> Reg<AeBlockMean3, R> { unsafe { Reg::new(self.address + 0xe4) } }
    pub const fn ae_block_mean_4(self) -> Reg<AeBlockMean4, R> { unsafe { Reg::new(self.address + 0xe8) } }
    pub const fn ae_block_mean_5(self) -> Reg<AeBlockMean5, R> { unsafe { Reg::new(self.address + 0xec) } }
    pub const fn ae_block_mean_6(self) -> Reg<AeBlockMean6, R> { unsafe { Reg::new(self.address + 0xf0) } }
    pub const fn sharp_ctrl0(self) -> Reg<SharpCtrl0, RW> { unsafe { Reg::new(self.address + 0xf4) } }
    pub const fn sharp_filter0(self) -> Reg<SharpFilter0, RW> { unsafe { Reg::new(self.address + 0xf8) } }
    pub const fn sharp_filter1(self) -> Reg<SharpFilter1, RW> { unsafe { Reg::new(self.address + 0xfc) } }
    pub const fn sharp_filter2(self) -> Reg<SharpFilter2, RW> { unsafe { Reg::new(self.address + 0x100) } }
    pub const fn sharp_matrix_ctrl(self) -> Reg<SharpMatrixCtrl, RW> { unsafe { Reg::new(self.address + 0x104) } }
    pub const fn sharp_ctrl1(self) -> Reg<SharpCtrl1, R> { unsafe { Reg::new(self.address + 0x108) } }
    pub const fn dma_cntl(self) -> Reg<DmaCntl, RW> { unsafe { Reg::new(self.address + 0x10c) } }
    pub const fn dma_raw_data(self) -> Reg<DmaRawData, RW> { unsafe { Reg::new(self.address + 0x110) } }
    pub const fn cam_cntl(self) -> Reg<CamCntl, RW> { unsafe { Reg::new(self.address + 0x114) } }
    pub const fn cam_conf(self) -> Reg<CamConf, RW> { unsafe { Reg::new(self.address + 0x118) } }
    pub const fn af_ctrl0(self) -> Reg<AfCtrl0, RW> { unsafe { Reg::new(self.address + 0x11c) } }
    pub const fn af_ctrl1(self) -> Reg<AfCtrl1, RW> { unsafe { Reg::new(self.address + 0x120) } }
    pub const fn af_gen_th_ctrl(self) -> Reg<AfGenThCtrl, RW> { unsafe { Reg::new(self.address + 0x124) } }
    pub const fn af_env_user_th_sum(self) -> Reg<AfEnvUserThSum, RW> { unsafe { Reg::new(self.address + 0x128) } }
    pub const fn af_env_user_th_lum(self) -> Reg<AfEnvUserThLum, RW> { unsafe { Reg::new(self.address + 0x12c) } }
    pub const fn af_threshold(self) -> Reg<AfThreshold, RW> { unsafe { Reg::new(self.address + 0x130) } }
    pub const fn af_hscale_a(self) -> Reg<AfHscaleA, RW> { unsafe { Reg::new(self.address + 0x134) } }
    pub const fn af_vscale_a(self) -> Reg<AfVscaleA, RW> { unsafe { Reg::new(self.address + 0x138) } }
    pub const fn af_hscale_b(self) -> Reg<AfHscaleB, RW> { unsafe { Reg::new(self.address + 0x13c) } }
    pub const fn af_vscale_b(self) -> Reg<AfVscaleB, RW> { unsafe { Reg::new(self.address + 0x140) } }
    pub const fn af_hscale_c(self) -> Reg<AfHscaleC, RW> { unsafe { Reg::new(self.address + 0x144) } }
    pub const fn af_vscale_c(self) -> Reg<AfVscaleC, RW> { unsafe { Reg::new(self.address + 0x148) } }
    pub const fn af_sum_a(self) -> Reg<AfSumA, R> { unsafe { Reg::new(self.address + 0x14c) } }
    pub const fn af_sum_b(self) -> Reg<AfSumB, R> { unsafe { Reg::new(self.address + 0x150) } }
    pub const fn af_sum_c(self) -> Reg<AfSumC, R> { unsafe { Reg::new(self.address + 0x154) } }
    pub const fn af_lum_a(self) -> Reg<AfLumA, R> { unsafe { Reg::new(self.address + 0x158) } }
    pub const fn af_lum_b(self) -> Reg<AfLumB, R> { unsafe { Reg::new(self.address + 0x15c) } }
    pub const fn af_lum_c(self) -> Reg<AfLumC, R> { unsafe { Reg::new(self.address + 0x160) } }
    pub const fn awb_mode(self) -> Reg<AwbMode, RW> { unsafe { Reg::new(self.address + 0x164) } }
    pub const fn awb_hscale(self) -> Reg<AwbHscale, RW> { unsafe { Reg::new(self.address + 0x168) } }
    pub const fn awb_vscale(self) -> Reg<AwbVscale, RW> { unsafe { Reg::new(self.address + 0x16c) } }
    pub const fn awb_th_lum(self) -> Reg<AwbThLum, RW> { unsafe { Reg::new(self.address + 0x170) } }
    pub const fn awb_th_rg(self) -> Reg<AwbThRg, RW> { unsafe { Reg::new(self.address + 0x174) } }
    pub const fn awb_th_bg(self) -> Reg<AwbThBg, RW> { unsafe { Reg::new(self.address + 0x178) } }
    pub const fn awb0_white_cnt(self) -> Reg<Awb0WhiteCnt, R> { unsafe { Reg::new(self.address + 0x17c) } }
    pub const fn awb0_acc_r(self) -> Reg<Awb0AccR, R> { unsafe { Reg::new(self.address + 0x180) } }
    pub const fn awb0_acc_g(self) -> Reg<Awb0AccG, R> { unsafe { Reg::new(self.address + 0x184) } }
    pub const fn awb0_acc_b(self) -> Reg<Awb0AccB, R> { unsafe { Reg::new(self.address + 0x188) } }
    pub const fn color_ctrl(self) -> Reg<ColorCtrl, RW> { unsafe { Reg::new(self.address + 0x18c) } }
    pub const fn blc_value(self) -> Reg<BlcValue, RW> { unsafe { Reg::new(self.address + 0x190) } }
    pub const fn blc_ctrl0(self) -> Reg<BlcCtrl0, RW> { unsafe { Reg::new(self.address + 0x194) } }
    pub const fn blc_ctrl1(self) -> Reg<BlcCtrl1, RW> { unsafe { Reg::new(self.address + 0x198) } }
    pub const fn blc_ctrl2(self) -> Reg<BlcCtrl2, RW> { unsafe { Reg::new(self.address + 0x19c) } }
    pub const fn blc_mean(self) -> Reg<BlcMean, R> { unsafe { Reg::new(self.address + 0x1a0) } }
    pub const fn hist_mode(self) -> Reg<HistMode, RW> { unsafe { Reg::new(self.address + 0x1a4) } }
    pub const fn hist_coeff(self) -> Reg<HistCoeff, RW> { unsafe { Reg::new(self.address + 0x1a8) } }
    pub const fn hist_offs(self) -> Reg<HistOffs, RW> { unsafe { Reg::new(self.address + 0x1ac) } }
    pub const fn hist_size(self) -> Reg<HistSize, RW> { unsafe { Reg::new(self.address + 0x1b0) } }
    pub const fn hist_seg0(self) -> Reg<HistSeg0, RW> { unsafe { Reg::new(self.address + 0x1b4) } }
    pub const fn hist_seg1(self) -> Reg<HistSeg1, RW> { unsafe { Reg::new(self.address + 0x1b8) } }
    pub const fn hist_seg2(self) -> Reg<HistSeg2, RW> { unsafe { Reg::new(self.address + 0x1bc) } }
    pub const fn hist_seg3(self) -> Reg<HistSeg3, RW> { unsafe { Reg::new(self.address + 0x1c0) } }
    pub const fn hist_weight0(self) -> Reg<HistWeight0, RW> { unsafe { Reg::new(self.address + 0x1c4) } }
    pub const fn hist_weight1(self) -> Reg<HistWeight1, RW> { unsafe { Reg::new(self.address + 0x1c8) } }
    pub const fn hist_weight2(self) -> Reg<HistWeight2, RW> { unsafe { Reg::new(self.address + 0x1cc) } }
    pub const fn hist_weight3(self) -> Reg<HistWeight3, RW> { unsafe { Reg::new(self.address + 0x1d0) } }
    pub const fn hist_weight4(self) -> Reg<HistWeight4, RW> { unsafe { Reg::new(self.address + 0x1d4) } }
    pub const fn hist_weight5(self) -> Reg<HistWeight5, RW> { unsafe { Reg::new(self.address + 0x1d8) } }
    pub const fn hist_weight6(self) -> Reg<HistWeight6, RW> { unsafe { Reg::new(self.address + 0x1dc) } }
    pub const fn hist_bin(self, n: usize) -> Reg<HistBin, R> { assert!(n < 16); unsafe { Reg::new(self.address + 0x1e0 + n * 0x4) } }
    pub const fn mem_aux_ctrl_0(self) -> Reg<MemAuxCtrl0, RW> { unsafe { Reg::new(self.address + 0x220) } }
    pub const fn mem_aux_ctrl_1(self) -> Reg<MemAuxCtrl1, RW> { unsafe { Reg::new(self.address + 0x224) } }
    pub const fn mem_aux_ctrl_2(self) -> Reg<MemAuxCtrl2, RW> { unsafe { Reg::new(self.address + 0x228) } }
    pub const fn mem_aux_ctrl_3(self) -> Reg<MemAuxCtrl3, RW> { unsafe { Reg::new(self.address + 0x22c) } }
    pub const fn mem_aux_ctrl_4(self) -> Reg<MemAuxCtrl4, RW> { unsafe { Reg::new(self.address + 0x230) } }
    pub const fn yuv_format(self) -> Reg<YuvFormat, RW> { unsafe { Reg::new(self.address + 0x234) } }
    pub const fn rdn_eco_cs(self) -> Reg<RdnEcoCs, RW> { unsafe { Reg::new(self.address + 0x238) } }
    pub const fn rdn_eco_low(self) -> Reg<RdnEcoLow, RW> { unsafe { Reg::new(self.address + 0x23c) } }
    pub const fn rdn_eco_high(self) -> Reg<RdnEcoHigh, RW> { unsafe { Reg::new(self.address + 0x240) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VerDate(pub u32);

impl VerDate {
    pub const fn ver_data(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ver_data(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkEn(pub u32);

impl ClkEn {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn clk_blc_force_on(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_clk_blc_force_on(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn clk_dpc_force_on(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_clk_dpc_force_on(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn clk_bf_force_on(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_clk_bf_force_on(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn clk_lsc_force_on(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_clk_lsc_force_on(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn clk_demosaic_force_on(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_clk_demosaic_force_on(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn clk_median_force_on(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_clk_median_force_on(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn clk_ccm_force_on(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_clk_ccm_force_on(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn clk_gamma_force_on(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_clk_gamma_force_on(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn clk_rgb2yuv_force_on(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_clk_rgb2yuv_force_on(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn clk_sharp_force_on(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_clk_sharp_force_on(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn clk_color_force_on(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_clk_color_force_on(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn clk_yuv2rgb_force_on(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_clk_yuv2rgb_force_on(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn clk_ae_force_on(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_clk_ae_force_on(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn clk_af_force_on(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_clk_af_force_on(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn clk_awb_force_on(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_clk_awb_force_on(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn clk_hist_force_on(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_clk_hist_force_on(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn clk_mipi_idi_force_on(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_clk_mipi_idi_force_on(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn isp_mem_clk_force_on(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_isp_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cntl(pub u32);

impl Cntl {
    pub const fn mipi_data_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mipi_data_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn isp_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_isp_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn blc_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_blc_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn dpc_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_dpc_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn bf_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_bf_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn lsc_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_lsc_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn demosaic_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_demosaic_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn median_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_median_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ccm_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ccm_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn gamma_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_gamma_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn rgb2yuv_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_rgb2yuv_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn sharp_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_sharp_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn color_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_color_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn yuv2rgb_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_yuv2rgb_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ae_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ae_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn af_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_af_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn awb_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_awb_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn hist_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_hist_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn byte_endian_order(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_byte_endian_order(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn isp_data_type(self) -> u32 { get(self.0, 25, 2) }
    pub const fn set_isp_data_type(&mut self, value: u32) { set(&mut self.0, 25, 2, value) }
    pub const fn isp_in_src(self) -> u32 { get(self.0, 27, 2) }
    pub const fn set_isp_in_src(&mut self, value: u32) { set(&mut self.0, 27, 2, value) }
    pub const fn isp_out_type(self) -> u32 { get(self.0, 29, 3) }
    pub const fn set_isp_out_type(&mut self, value: u32) { set(&mut self.0, 29, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HsyncCnt(pub u32);

impl HsyncCnt {
    pub const fn hsync_cnt(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_hsync_cnt(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FrameCfg(pub u32);

impl FrameCfg {
    pub const fn vadr_num(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_vadr_num(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn hadr_num(self) -> u32 { get(self.0, 12, 12) }
    pub const fn set_hadr_num(&mut self, value: u32) { set(&mut self.0, 12, 12, value) }
    pub const fn bayer_mode(self) -> u32 { get(self.0, 27, 2) }
    pub const fn set_bayer_mode(&mut self, value: u32) { set(&mut self.0, 27, 2, value) }
    pub const fn hsync_start_exist(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_hsync_start_exist(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn hsync_end_exist(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_hsync_end_exist(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CcmCoef0(pub u32);

impl CcmCoef0 {
    pub const fn ccm_rr(self) -> u32 { get(self.0, 0, 13) }
    pub const fn set_ccm_rr(&mut self, value: u32) { set(&mut self.0, 0, 13, value) }
    pub const fn ccm_rg(self) -> u32 { get(self.0, 13, 13) }
    pub const fn set_ccm_rg(&mut self, value: u32) { set(&mut self.0, 13, 13, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CcmCoef1(pub u32);

impl CcmCoef1 {
    pub const fn ccm_rb(self) -> u32 { get(self.0, 0, 13) }
    pub const fn set_ccm_rb(&mut self, value: u32) { set(&mut self.0, 0, 13, value) }
    pub const fn ccm_gr(self) -> u32 { get(self.0, 13, 13) }
    pub const fn set_ccm_gr(&mut self, value: u32) { set(&mut self.0, 13, 13, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CcmCoef3(pub u32);

impl CcmCoef3 {
    pub const fn ccm_gg(self) -> u32 { get(self.0, 0, 13) }
    pub const fn set_ccm_gg(&mut self, value: u32) { set(&mut self.0, 0, 13, value) }
    pub const fn ccm_gb(self) -> u32 { get(self.0, 13, 13) }
    pub const fn set_ccm_gb(&mut self, value: u32) { set(&mut self.0, 13, 13, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CcmCoef4(pub u32);

impl CcmCoef4 {
    pub const fn ccm_br(self) -> u32 { get(self.0, 0, 13) }
    pub const fn set_ccm_br(&mut self, value: u32) { set(&mut self.0, 0, 13, value) }
    pub const fn ccm_bg(self) -> u32 { get(self.0, 13, 13) }
    pub const fn set_ccm_bg(&mut self, value: u32) { set(&mut self.0, 13, 13, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CcmCoef5(pub u32);

impl CcmCoef5 {
    pub const fn ccm_bb(self) -> u32 { get(self.0, 0, 13) }
    pub const fn set_ccm_bb(&mut self, value: u32) { set(&mut self.0, 0, 13, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BfMatrixCtrl(pub u32);

impl BfMatrixCtrl {
    pub const fn bf_tail_pixen_pulse_tl(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_bf_tail_pixen_pulse_tl(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn bf_tail_pixen_pulse_th(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_bf_tail_pixen_pulse_th(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn bf_padding_data(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_bf_padding_data(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn bf_padding_mode(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_bf_padding_mode(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BfSigma(pub u32);

impl BfSigma {
    pub const fn sigma(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_sigma(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BfGau0(pub u32);

impl BfGau0 {
    pub const fn gau_template21(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_gau_template21(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn gau_template20(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_gau_template20(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn gau_template12(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_gau_template12(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn gau_template11(self) -> u32 { get(self.0, 12, 4) }
    pub const fn set_gau_template11(&mut self, value: u32) { set(&mut self.0, 12, 4, value) }
    pub const fn gau_template10(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_gau_template10(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn gau_template02(self) -> u32 { get(self.0, 20, 4) }
    pub const fn set_gau_template02(&mut self, value: u32) { set(&mut self.0, 20, 4, value) }
    pub const fn gau_template01(self) -> u32 { get(self.0, 24, 4) }
    pub const fn set_gau_template01(&mut self, value: u32) { set(&mut self.0, 24, 4, value) }
    pub const fn gau_template00(self) -> u32 { get(self.0, 28, 4) }
    pub const fn set_gau_template00(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BfGau1(pub u32);

impl BfGau1 {
    pub const fn gau_template22(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_gau_template22(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpcCtrl(pub u32);

impl DpcCtrl {
    pub const fn dpc_check_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dpc_check_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn sta_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sta_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn dyn_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_dyn_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn dpc_black_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_dpc_black_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn dpc_method_sel(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_dpc_method_sel(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn dpc_check_od_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_dpc_check_od_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpcConf(pub u32);

impl DpcConf {
    pub const fn dpc_threshold_l(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_dpc_threshold_l(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn dpc_threshold_h(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_dpc_threshold_h(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn dpc_factor_dark(self) -> u32 { get(self.0, 16, 6) }
    pub const fn set_dpc_factor_dark(&mut self, value: u32) { set(&mut self.0, 16, 6, value) }
    pub const fn dpc_factor_brig(self) -> u32 { get(self.0, 22, 6) }
    pub const fn set_dpc_factor_brig(&mut self, value: u32) { set(&mut self.0, 22, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpcMatrixCtrl(pub u32);

impl DpcMatrixCtrl {
    pub const fn dpc_tail_pixen_pulse_tl(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_dpc_tail_pixen_pulse_tl(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn dpc_tail_pixen_pulse_th(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_dpc_tail_pixen_pulse_th(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn dpc_padding_data(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_dpc_padding_data(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn dpc_padding_mode(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_dpc_padding_mode(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpcDeadpixCnt(pub u32);

impl DpcDeadpixCnt {
    pub const fn dpc_deadpix_cnt(self) -> u32 { get(self.0, 0, 10) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LutCmd(pub u32);

impl LutCmd {
    pub const fn set_lut_addr(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn set_lut_num(&mut self, value: u32) { set(&mut self.0, 12, 4, value) }
    pub const fn set_lut_cmd(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LutWdata(pub u32);

impl LutWdata {
    pub const fn lut_wdata(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_lut_wdata(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LutRdata(pub u32);

impl LutRdata {
    pub const fn lut_rdata(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LscTablesize(pub u32);

impl LscTablesize {
    pub const fn lsc_xtablesize(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_lsc_xtablesize(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DemosaicMatrixCtrl(pub u32);

impl DemosaicMatrixCtrl {
    pub const fn demosaic_tail_pixen_pulse_tl(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_demosaic_tail_pixen_pulse_tl(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn demosaic_tail_pixen_pulse_th(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_demosaic_tail_pixen_pulse_th(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn demosaic_padding_data(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_demosaic_padding_data(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn demosaic_padding_mode(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_demosaic_padding_mode(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DemosaicGradRatio(pub u32);

impl DemosaicGradRatio {
    pub const fn demosaic_grad_ratio(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_demosaic_grad_ratio(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MedianMatrixCtrl(pub u32);

impl MedianMatrixCtrl {
    pub const fn median_padding_data(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_median_padding_data(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn median_padding_mode(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_median_padding_mode(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn isp_data_type_err_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_isp_data_type_err_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn isp_async_fifo_ovf_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_isp_async_fifo_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn isp_buf_full_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_isp_buf_full_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn isp_hvnum_setting_err_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_isp_hvnum_setting_err_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn isp_data_type_setting_err_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_isp_data_type_setting_err_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn isp_mipi_hnum_unmatch_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_isp_mipi_hnum_unmatch_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dpc_check_done_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dpc_check_done_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gamma_xcoord_err_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gamma_xcoord_err_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ae_monitor_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ae_monitor_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ae_frame_done_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ae_frame_done_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn af_fdone_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_af_fdone_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn af_env_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_af_env_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn awb_fdone_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_awb_fdone_int_raw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn hist_fdone_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_hist_fdone_int_raw(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn frame_int_raw(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_frame_int_raw(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn blc_frame_int_raw(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_blc_frame_int_raw(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn lsc_frame_int_raw(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_lsc_frame_int_raw(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn dpc_frame_int_raw(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_dpc_frame_int_raw(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn bf_frame_int_raw(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_bf_frame_int_raw(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn demosaic_frame_int_raw(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_demosaic_frame_int_raw(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn median_frame_int_raw(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_median_frame_int_raw(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn ccm_frame_int_raw(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_ccm_frame_int_raw(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gamma_frame_int_raw(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gamma_frame_int_raw(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn rgb2yuv_frame_int_raw(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_rgb2yuv_frame_int_raw(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn sharp_frame_int_raw(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_sharp_frame_int_raw(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn color_frame_int_raw(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_color_frame_int_raw(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn yuv2rgb_frame_int_raw(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_yuv2rgb_frame_int_raw(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn tail_idi_frame_int_raw(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_tail_idi_frame_int_raw(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn header_idi_frame_int_raw(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_header_idi_frame_int_raw(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn isp_data_type_err_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn isp_async_fifo_ovf_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn isp_buf_full_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn isp_hvnum_setting_err_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn isp_data_type_setting_err_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn isp_mipi_hnum_unmatch_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn dpc_check_done_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn gamma_xcoord_err_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn ae_monitor_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn ae_frame_done_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn af_fdone_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn af_env_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn awb_fdone_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn hist_fdone_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn frame_int_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn blc_frame_int_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn lsc_frame_int_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn dpc_frame_int_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn bf_frame_int_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn demosaic_frame_int_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn median_frame_int_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn ccm_frame_int_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn gamma_frame_int_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn rgb2yuv_frame_int_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn sharp_frame_int_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn color_frame_int_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn yuv2rgb_frame_int_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn tail_idi_frame_int_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn header_idi_frame_int_st(self) -> bool { get(self.0, 28, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn isp_data_type_err_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_isp_data_type_err_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn isp_async_fifo_ovf_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_isp_async_fifo_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn isp_buf_full_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_isp_buf_full_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn isp_hvnum_setting_err_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_isp_hvnum_setting_err_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn isp_data_type_setting_err_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_isp_data_type_setting_err_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn isp_mipi_hnum_unmatch_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_isp_mipi_hnum_unmatch_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dpc_check_done_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dpc_check_done_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn gamma_xcoord_err_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_gamma_xcoord_err_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ae_monitor_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ae_monitor_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ae_frame_done_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ae_frame_done_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn af_fdone_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_af_fdone_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn af_env_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_af_env_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn awb_fdone_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_awb_fdone_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn hist_fdone_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_hist_fdone_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn frame_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_frame_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn blc_frame_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_blc_frame_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn lsc_frame_int_ena(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_lsc_frame_int_ena(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn dpc_frame_int_ena(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_dpc_frame_int_ena(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn bf_frame_int_ena(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_bf_frame_int_ena(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn demosaic_frame_int_ena(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_demosaic_frame_int_ena(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn median_frame_int_ena(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_median_frame_int_ena(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn ccm_frame_int_ena(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_ccm_frame_int_ena(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn gamma_frame_int_ena(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_gamma_frame_int_ena(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn rgb2yuv_frame_int_ena(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_rgb2yuv_frame_int_ena(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn sharp_frame_int_ena(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_sharp_frame_int_ena(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn color_frame_int_ena(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_color_frame_int_ena(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn yuv2rgb_frame_int_ena(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_yuv2rgb_frame_int_ena(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn tail_idi_frame_int_ena(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_tail_idi_frame_int_ena(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn header_idi_frame_int_ena(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_header_idi_frame_int_ena(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_isp_data_type_err_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_isp_async_fifo_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_isp_buf_full_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_isp_hvnum_setting_err_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_isp_data_type_setting_err_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_isp_mipi_hnum_unmatch_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_dpc_check_done_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_gamma_xcoord_err_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_ae_monitor_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_ae_frame_done_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_af_fdone_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_af_env_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_awb_fdone_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_hist_fdone_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_frame_int_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_blc_frame_int_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_lsc_frame_int_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_dpc_frame_int_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_bf_frame_int_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_demosaic_frame_int_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_median_frame_int_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_ccm_frame_int_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_gamma_frame_int_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_rgb2yuv_frame_int_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_sharp_frame_int_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_color_frame_int_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_yuv2rgb_frame_int_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_tail_idi_frame_int_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_header_idi_frame_int_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GammaCtrl(pub u32);

impl GammaCtrl {
    pub const fn gamma_update(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_gamma_update(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn gamma_b_last_correct(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_gamma_b_last_correct(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn gamma_g_last_correct(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_gamma_g_last_correct(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn gamma_r_last_correct(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_gamma_r_last_correct(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GammaRy1(pub u32);

impl GammaRy1 {
    pub const fn gamma_r_y03(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_gamma_r_y03(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn gamma_r_y02(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_gamma_r_y02(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn gamma_r_y01(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_gamma_r_y01(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn gamma_r_y00(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_gamma_r_y00(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GammaRy2(pub u32);

impl GammaRy2 {
    pub const fn gamma_r_y07(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_gamma_r_y07(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn gamma_r_y06(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_gamma_r_y06(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn gamma_r_y05(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_gamma_r_y05(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn gamma_r_y04(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_gamma_r_y04(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GammaRy3(pub u32);

impl GammaRy3 {
    pub const fn gamma_r_y0b(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_gamma_r_y0b(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn gamma_r_y0a(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_gamma_r_y0a(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn gamma_r_y09(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_gamma_r_y09(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn gamma_r_y08(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_gamma_r_y08(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GammaRy4(pub u32);

impl GammaRy4 {
    pub const fn gamma_r_y0f(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_gamma_r_y0f(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn gamma_r_y0e(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_gamma_r_y0e(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn gamma_r_y0d(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_gamma_r_y0d(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn gamma_r_y0c(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_gamma_r_y0c(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GammaGy1(pub u32);

impl GammaGy1 {
    pub const fn gamma_g_y03(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_gamma_g_y03(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn gamma_g_y02(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_gamma_g_y02(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn gamma_g_y01(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_gamma_g_y01(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn gamma_g_y00(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_gamma_g_y00(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GammaGy2(pub u32);

impl GammaGy2 {
    pub const fn gamma_g_y07(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_gamma_g_y07(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn gamma_g_y06(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_gamma_g_y06(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn gamma_g_y05(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_gamma_g_y05(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn gamma_g_y04(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_gamma_g_y04(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GammaGy3(pub u32);

impl GammaGy3 {
    pub const fn gamma_g_y0b(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_gamma_g_y0b(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn gamma_g_y0a(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_gamma_g_y0a(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn gamma_g_y09(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_gamma_g_y09(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn gamma_g_y08(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_gamma_g_y08(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GammaGy4(pub u32);

impl GammaGy4 {
    pub const fn gamma_g_y0f(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_gamma_g_y0f(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn gamma_g_y0e(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_gamma_g_y0e(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn gamma_g_y0d(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_gamma_g_y0d(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn gamma_g_y0c(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_gamma_g_y0c(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GammaBy1(pub u32);

impl GammaBy1 {
    pub const fn gamma_b_y03(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_gamma_b_y03(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn gamma_b_y02(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_gamma_b_y02(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn gamma_b_y01(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_gamma_b_y01(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn gamma_b_y00(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_gamma_b_y00(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GammaBy2(pub u32);

impl GammaBy2 {
    pub const fn gamma_b_y07(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_gamma_b_y07(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn gamma_b_y06(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_gamma_b_y06(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn gamma_b_y05(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_gamma_b_y05(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn gamma_b_y04(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_gamma_b_y04(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GammaBy3(pub u32);

impl GammaBy3 {
    pub const fn gamma_b_y0b(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_gamma_b_y0b(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn gamma_b_y0a(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_gamma_b_y0a(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn gamma_b_y09(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_gamma_b_y09(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn gamma_b_y08(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_gamma_b_y08(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GammaBy4(pub u32);

impl GammaBy4 {
    pub const fn gamma_b_y0f(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_gamma_b_y0f(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn gamma_b_y0e(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_gamma_b_y0e(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn gamma_b_y0d(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_gamma_b_y0d(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn gamma_b_y0c(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_gamma_b_y0c(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GammaRx1(pub u32);

impl GammaRx1 {
    pub const fn gamma_r_x07(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_gamma_r_x07(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn gamma_r_x06(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_gamma_r_x06(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
    pub const fn gamma_r_x05(self) -> u32 { get(self.0, 6, 3) }
    pub const fn set_gamma_r_x05(&mut self, value: u32) { set(&mut self.0, 6, 3, value) }
    pub const fn gamma_r_x04(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_gamma_r_x04(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn gamma_r_x03(self) -> u32 { get(self.0, 12, 3) }
    pub const fn set_gamma_r_x03(&mut self, value: u32) { set(&mut self.0, 12, 3, value) }
    pub const fn gamma_r_x02(self) -> u32 { get(self.0, 15, 3) }
    pub const fn set_gamma_r_x02(&mut self, value: u32) { set(&mut self.0, 15, 3, value) }
    pub const fn gamma_r_x01(self) -> u32 { get(self.0, 18, 3) }
    pub const fn set_gamma_r_x01(&mut self, value: u32) { set(&mut self.0, 18, 3, value) }
    pub const fn gamma_r_x00(self) -> u32 { get(self.0, 21, 3) }
    pub const fn set_gamma_r_x00(&mut self, value: u32) { set(&mut self.0, 21, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GammaRx2(pub u32);

impl GammaRx2 {
    pub const fn gamma_r_x0f(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_gamma_r_x0f(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn gamma_r_x0e(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_gamma_r_x0e(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
    pub const fn gamma_r_x0d(self) -> u32 { get(self.0, 6, 3) }
    pub const fn set_gamma_r_x0d(&mut self, value: u32) { set(&mut self.0, 6, 3, value) }
    pub const fn gamma_r_x0c(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_gamma_r_x0c(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn gamma_r_x0b(self) -> u32 { get(self.0, 12, 3) }
    pub const fn set_gamma_r_x0b(&mut self, value: u32) { set(&mut self.0, 12, 3, value) }
    pub const fn gamma_r_x0a(self) -> u32 { get(self.0, 15, 3) }
    pub const fn set_gamma_r_x0a(&mut self, value: u32) { set(&mut self.0, 15, 3, value) }
    pub const fn gamma_r_x09(self) -> u32 { get(self.0, 18, 3) }
    pub const fn set_gamma_r_x09(&mut self, value: u32) { set(&mut self.0, 18, 3, value) }
    pub const fn gamma_r_x08(self) -> u32 { get(self.0, 21, 3) }
    pub const fn set_gamma_r_x08(&mut self, value: u32) { set(&mut self.0, 21, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GammaGx1(pub u32);

impl GammaGx1 {
    pub const fn gamma_g_x07(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_gamma_g_x07(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn gamma_g_x06(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_gamma_g_x06(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
    pub const fn gamma_g_x05(self) -> u32 { get(self.0, 6, 3) }
    pub const fn set_gamma_g_x05(&mut self, value: u32) { set(&mut self.0, 6, 3, value) }
    pub const fn gamma_g_x04(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_gamma_g_x04(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn gamma_g_x03(self) -> u32 { get(self.0, 12, 3) }
    pub const fn set_gamma_g_x03(&mut self, value: u32) { set(&mut self.0, 12, 3, value) }
    pub const fn gamma_g_x02(self) -> u32 { get(self.0, 15, 3) }
    pub const fn set_gamma_g_x02(&mut self, value: u32) { set(&mut self.0, 15, 3, value) }
    pub const fn gamma_g_x01(self) -> u32 { get(self.0, 18, 3) }
    pub const fn set_gamma_g_x01(&mut self, value: u32) { set(&mut self.0, 18, 3, value) }
    pub const fn gamma_g_x00(self) -> u32 { get(self.0, 21, 3) }
    pub const fn set_gamma_g_x00(&mut self, value: u32) { set(&mut self.0, 21, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GammaGx2(pub u32);

impl GammaGx2 {
    pub const fn gamma_g_x0f(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_gamma_g_x0f(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn gamma_g_x0e(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_gamma_g_x0e(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
    pub const fn gamma_g_x0d(self) -> u32 { get(self.0, 6, 3) }
    pub const fn set_gamma_g_x0d(&mut self, value: u32) { set(&mut self.0, 6, 3, value) }
    pub const fn gamma_g_x0c(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_gamma_g_x0c(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn gamma_g_x0b(self) -> u32 { get(self.0, 12, 3) }
    pub const fn set_gamma_g_x0b(&mut self, value: u32) { set(&mut self.0, 12, 3, value) }
    pub const fn gamma_g_x0a(self) -> u32 { get(self.0, 15, 3) }
    pub const fn set_gamma_g_x0a(&mut self, value: u32) { set(&mut self.0, 15, 3, value) }
    pub const fn gamma_g_x09(self) -> u32 { get(self.0, 18, 3) }
    pub const fn set_gamma_g_x09(&mut self, value: u32) { set(&mut self.0, 18, 3, value) }
    pub const fn gamma_g_x08(self) -> u32 { get(self.0, 21, 3) }
    pub const fn set_gamma_g_x08(&mut self, value: u32) { set(&mut self.0, 21, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GammaBx1(pub u32);

impl GammaBx1 {
    pub const fn gamma_b_x07(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_gamma_b_x07(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn gamma_b_x06(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_gamma_b_x06(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
    pub const fn gamma_b_x05(self) -> u32 { get(self.0, 6, 3) }
    pub const fn set_gamma_b_x05(&mut self, value: u32) { set(&mut self.0, 6, 3, value) }
    pub const fn gamma_b_x04(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_gamma_b_x04(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn gamma_b_x03(self) -> u32 { get(self.0, 12, 3) }
    pub const fn set_gamma_b_x03(&mut self, value: u32) { set(&mut self.0, 12, 3, value) }
    pub const fn gamma_b_x02(self) -> u32 { get(self.0, 15, 3) }
    pub const fn set_gamma_b_x02(&mut self, value: u32) { set(&mut self.0, 15, 3, value) }
    pub const fn gamma_b_x01(self) -> u32 { get(self.0, 18, 3) }
    pub const fn set_gamma_b_x01(&mut self, value: u32) { set(&mut self.0, 18, 3, value) }
    pub const fn gamma_b_x00(self) -> u32 { get(self.0, 21, 3) }
    pub const fn set_gamma_b_x00(&mut self, value: u32) { set(&mut self.0, 21, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GammaBx2(pub u32);

impl GammaBx2 {
    pub const fn gamma_b_x0f(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_gamma_b_x0f(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn gamma_b_x0e(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_gamma_b_x0e(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
    pub const fn gamma_b_x0d(self) -> u32 { get(self.0, 6, 3) }
    pub const fn set_gamma_b_x0d(&mut self, value: u32) { set(&mut self.0, 6, 3, value) }
    pub const fn gamma_b_x0c(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_gamma_b_x0c(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn gamma_b_x0b(self) -> u32 { get(self.0, 12, 3) }
    pub const fn set_gamma_b_x0b(&mut self, value: u32) { set(&mut self.0, 12, 3, value) }
    pub const fn gamma_b_x0a(self) -> u32 { get(self.0, 15, 3) }
    pub const fn set_gamma_b_x0a(&mut self, value: u32) { set(&mut self.0, 15, 3, value) }
    pub const fn gamma_b_x09(self) -> u32 { get(self.0, 18, 3) }
    pub const fn set_gamma_b_x09(&mut self, value: u32) { set(&mut self.0, 18, 3, value) }
    pub const fn gamma_b_x08(self) -> u32 { get(self.0, 21, 3) }
    pub const fn set_gamma_b_x08(&mut self, value: u32) { set(&mut self.0, 21, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AeCtrl(pub u32);

impl AeCtrl {
    pub const fn set_ae_update(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ae_select(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ae_select(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AeMonitor(pub u32);

impl AeMonitor {
    pub const fn ae_monitor_tl(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_ae_monitor_tl(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn ae_monitor_th(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_ae_monitor_th(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn ae_monitor_period(self) -> u32 { get(self.0, 16, 6) }
    pub const fn set_ae_monitor_period(&mut self, value: u32) { set(&mut self.0, 16, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AeBx(pub u32);

impl AeBx {
    pub const fn ae_x_bsize(self) -> u32 { get(self.0, 0, 11) }
    pub const fn set_ae_x_bsize(&mut self, value: u32) { set(&mut self.0, 0, 11, value) }
    pub const fn ae_x_start(self) -> u32 { get(self.0, 11, 11) }
    pub const fn set_ae_x_start(&mut self, value: u32) { set(&mut self.0, 11, 11, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AeBy(pub u32);

impl AeBy {
    pub const fn ae_y_bsize(self) -> u32 { get(self.0, 0, 11) }
    pub const fn set_ae_y_bsize(&mut self, value: u32) { set(&mut self.0, 0, 11, value) }
    pub const fn ae_y_start(self) -> u32 { get(self.0, 11, 11) }
    pub const fn set_ae_y_start(&mut self, value: u32) { set(&mut self.0, 11, 11, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AeWinpixnum(pub u32);

impl AeWinpixnum {
    pub const fn ae_subwin_pixnum(self) -> u32 { get(self.0, 0, 17) }
    pub const fn set_ae_subwin_pixnum(&mut self, value: u32) { set(&mut self.0, 0, 17, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AeWinReciprocal(pub u32);

impl AeWinReciprocal {
    pub const fn ae_subwin_recip(self) -> u32 { get(self.0, 0, 20) }
    pub const fn set_ae_subwin_recip(&mut self, value: u32) { set(&mut self.0, 0, 20, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AeBlockMean0(pub u32);

impl AeBlockMean0 {
    pub const fn ae_b03_mean(self) -> u32 { get(self.0, 0, 8) }
    pub const fn ae_b02_mean(self) -> u32 { get(self.0, 8, 8) }
    pub const fn ae_b01_mean(self) -> u32 { get(self.0, 16, 8) }
    pub const fn ae_b00_mean(self) -> u32 { get(self.0, 24, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AeBlockMean1(pub u32);

impl AeBlockMean1 {
    pub const fn ae_b12_mean(self) -> u32 { get(self.0, 0, 8) }
    pub const fn ae_b11_mean(self) -> u32 { get(self.0, 8, 8) }
    pub const fn ae_b10_mean(self) -> u32 { get(self.0, 16, 8) }
    pub const fn ae_b04_mean(self) -> u32 { get(self.0, 24, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AeBlockMean2(pub u32);

impl AeBlockMean2 {
    pub const fn ae_b21_mean(self) -> u32 { get(self.0, 0, 8) }
    pub const fn ae_b20_mean(self) -> u32 { get(self.0, 8, 8) }
    pub const fn ae_b14_mean(self) -> u32 { get(self.0, 16, 8) }
    pub const fn ae_b13_mean(self) -> u32 { get(self.0, 24, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AeBlockMean3(pub u32);

impl AeBlockMean3 {
    pub const fn ae_b30_mean(self) -> u32 { get(self.0, 0, 8) }
    pub const fn ae_b24_mean(self) -> u32 { get(self.0, 8, 8) }
    pub const fn ae_b23_mean(self) -> u32 { get(self.0, 16, 8) }
    pub const fn ae_b22_mean(self) -> u32 { get(self.0, 24, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AeBlockMean4(pub u32);

impl AeBlockMean4 {
    pub const fn ae_b34_mean(self) -> u32 { get(self.0, 0, 8) }
    pub const fn ae_b33_mean(self) -> u32 { get(self.0, 8, 8) }
    pub const fn ae_b32_mean(self) -> u32 { get(self.0, 16, 8) }
    pub const fn ae_b31_mean(self) -> u32 { get(self.0, 24, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AeBlockMean5(pub u32);

impl AeBlockMean5 {
    pub const fn ae_b43_mean(self) -> u32 { get(self.0, 0, 8) }
    pub const fn ae_b42_mean(self) -> u32 { get(self.0, 8, 8) }
    pub const fn ae_b41_mean(self) -> u32 { get(self.0, 16, 8) }
    pub const fn ae_b40_mean(self) -> u32 { get(self.0, 24, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AeBlockMean6(pub u32);

impl AeBlockMean6 {
    pub const fn ae_b44_mean(self) -> u32 { get(self.0, 24, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SharpCtrl0(pub u32);

impl SharpCtrl0 {
    pub const fn sharp_threshold_low(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_sharp_threshold_low(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn sharp_threshold_high(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_sharp_threshold_high(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn sharp_amount_low(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_sharp_amount_low(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn sharp_amount_high(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_sharp_amount_high(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SharpFilter0(pub u32);

impl SharpFilter0 {
    pub const fn sharp_filter_coe00(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_sharp_filter_coe00(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn sharp_filter_coe01(self) -> u32 { get(self.0, 5, 5) }
    pub const fn set_sharp_filter_coe01(&mut self, value: u32) { set(&mut self.0, 5, 5, value) }
    pub const fn sharp_filter_coe02(self) -> u32 { get(self.0, 10, 5) }
    pub const fn set_sharp_filter_coe02(&mut self, value: u32) { set(&mut self.0, 10, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SharpFilter1(pub u32);

impl SharpFilter1 {
    pub const fn sharp_filter_coe10(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_sharp_filter_coe10(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn sharp_filter_coe11(self) -> u32 { get(self.0, 5, 5) }
    pub const fn set_sharp_filter_coe11(&mut self, value: u32) { set(&mut self.0, 5, 5, value) }
    pub const fn sharp_filter_coe12(self) -> u32 { get(self.0, 10, 5) }
    pub const fn set_sharp_filter_coe12(&mut self, value: u32) { set(&mut self.0, 10, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SharpFilter2(pub u32);

impl SharpFilter2 {
    pub const fn sharp_filter_coe20(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_sharp_filter_coe20(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn sharp_filter_coe21(self) -> u32 { get(self.0, 5, 5) }
    pub const fn set_sharp_filter_coe21(&mut self, value: u32) { set(&mut self.0, 5, 5, value) }
    pub const fn sharp_filter_coe22(self) -> u32 { get(self.0, 10, 5) }
    pub const fn set_sharp_filter_coe22(&mut self, value: u32) { set(&mut self.0, 10, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SharpMatrixCtrl(pub u32);

impl SharpMatrixCtrl {
    pub const fn sharp_tail_pixen_pulse_tl(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_sharp_tail_pixen_pulse_tl(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn sharp_tail_pixen_pulse_th(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_sharp_tail_pixen_pulse_th(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn sharp_padding_data(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_sharp_padding_data(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn sharp_padding_mode(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_sharp_padding_mode(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SharpCtrl1(pub u32);

impl SharpCtrl1 {
    pub const fn sharp_gradient_max(self) -> u32 { get(self.0, 0, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaCntl(pub u32);

impl DmaCntl {
    pub const fn set_dma_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn dma_update_reg(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_dma_update_reg(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn dma_data_type(self) -> u32 { get(self.0, 2, 6) }
    pub const fn set_dma_data_type(&mut self, value: u32) { set(&mut self.0, 2, 6, value) }
    pub const fn dma_burst_len(self) -> u32 { get(self.0, 8, 12) }
    pub const fn set_dma_burst_len(&mut self, value: u32) { set(&mut self.0, 8, 12, value) }
    pub const fn dma_interval(self) -> u32 { get(self.0, 20, 12) }
    pub const fn set_dma_interval(&mut self, value: u32) { set(&mut self.0, 20, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaRawData(pub u32);

impl DmaRawData {
    pub const fn dma_raw_num_total(self) -> u32 { get(self.0, 0, 22) }
    pub const fn set_dma_raw_num_total(&mut self, value: u32) { set(&mut self.0, 0, 22, value) }
    pub const fn set_dma_raw_num_total_set(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CamCntl(pub u32);

impl CamCntl {
    pub const fn cam_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cam_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn cam_update_reg(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_cam_update_reg(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn cam_reset(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_cam_reset(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn cam_clk_inv(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_cam_clk_inv(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CamConf(pub u32);

impl CamConf {
    pub const fn cam_data_order(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cam_data_order(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn cam_2byte_mode(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_cam_2byte_mode(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn cam_data_type(self) -> u32 { get(self.0, 2, 6) }
    pub const fn set_cam_data_type(&mut self, value: u32) { set(&mut self.0, 2, 6, value) }
    pub const fn cam_de_inv(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_cam_de_inv(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn cam_hsync_inv(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_cam_hsync_inv(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn cam_vsync_inv(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_cam_vsync_inv(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn cam_vsync_filter_thres(self) -> u32 { get(self.0, 11, 3) }
    pub const fn set_cam_vsync_filter_thres(&mut self, value: u32) { set(&mut self.0, 11, 3, value) }
    pub const fn cam_vsync_filter_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_cam_vsync_filter_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AfCtrl0(pub u32);

impl AfCtrl0 {
    pub const fn af_auto_update(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_af_auto_update(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_af_manual_update(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn af_env_threshold(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_af_env_threshold(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn af_env_period(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_af_env_period(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AfCtrl1(pub u32);

impl AfCtrl1 {
    pub const fn af_thpixnum(self) -> u32 { get(self.0, 0, 22) }
    pub const fn set_af_thpixnum(&mut self, value: u32) { set(&mut self.0, 0, 22, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AfGenThCtrl(pub u32);

impl AfGenThCtrl {
    pub const fn af_gen_threshold_min(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_af_gen_threshold_min(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn af_gen_threshold_max(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_af_gen_threshold_max(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AfEnvUserThSum(pub u32);

impl AfEnvUserThSum {
    pub const fn af_env_user_threshold_sum(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_af_env_user_threshold_sum(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AfEnvUserThLum(pub u32);

impl AfEnvUserThLum {
    pub const fn af_env_user_threshold_lum(self) -> u32 { get(self.0, 0, 30) }
    pub const fn set_af_env_user_threshold_lum(&mut self, value: u32) { set(&mut self.0, 0, 30, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AfThreshold(pub u32);

impl AfThreshold {
    pub const fn af_threshold(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_af_threshold(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn af_gen_threshold(self) -> u32 { get(self.0, 16, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AfHscaleA(pub u32);

impl AfHscaleA {
    pub const fn af_rpoint_a(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_af_rpoint_a(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn af_lpoint_a(self) -> u32 { get(self.0, 16, 12) }
    pub const fn set_af_lpoint_a(&mut self, value: u32) { set(&mut self.0, 16, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AfVscaleA(pub u32);

impl AfVscaleA {
    pub const fn af_bpoint_a(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_af_bpoint_a(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn af_tpoint_a(self) -> u32 { get(self.0, 16, 12) }
    pub const fn set_af_tpoint_a(&mut self, value: u32) { set(&mut self.0, 16, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AfHscaleB(pub u32);

impl AfHscaleB {
    pub const fn af_rpoint_b(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_af_rpoint_b(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn af_lpoint_b(self) -> u32 { get(self.0, 16, 12) }
    pub const fn set_af_lpoint_b(&mut self, value: u32) { set(&mut self.0, 16, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AfVscaleB(pub u32);

impl AfVscaleB {
    pub const fn af_bpoint_b(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_af_bpoint_b(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn af_tpoint_b(self) -> u32 { get(self.0, 16, 12) }
    pub const fn set_af_tpoint_b(&mut self, value: u32) { set(&mut self.0, 16, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AfHscaleC(pub u32);

impl AfHscaleC {
    pub const fn af_rpoint_c(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_af_rpoint_c(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn af_lpoint_c(self) -> u32 { get(self.0, 16, 12) }
    pub const fn set_af_lpoint_c(&mut self, value: u32) { set(&mut self.0, 16, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AfVscaleC(pub u32);

impl AfVscaleC {
    pub const fn af_bpoint_c(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_af_bpoint_c(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn af_tpoint_c(self) -> u32 { get(self.0, 16, 12) }
    pub const fn set_af_tpoint_c(&mut self, value: u32) { set(&mut self.0, 16, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AfSumA(pub u32);

impl AfSumA {
    pub const fn af_suma(self) -> u32 { get(self.0, 0, 30) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AfSumB(pub u32);

impl AfSumB {
    pub const fn af_sumb(self) -> u32 { get(self.0, 0, 30) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AfSumC(pub u32);

impl AfSumC {
    pub const fn af_sumc(self) -> u32 { get(self.0, 0, 30) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AfLumA(pub u32);

impl AfLumA {
    pub const fn af_luma(self) -> u32 { get(self.0, 0, 28) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AfLumB(pub u32);

impl AfLumB {
    pub const fn af_lumb(self) -> u32 { get(self.0, 0, 28) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AfLumC(pub u32);

impl AfLumC {
    pub const fn af_lumc(self) -> u32 { get(self.0, 0, 28) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AwbMode(pub u32);

impl AwbMode {
    pub const fn awb_mode(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_awb_mode(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn awb_sample(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_awb_sample(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AwbHscale(pub u32);

impl AwbHscale {
    pub const fn awb_rpoint(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_awb_rpoint(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn awb_lpoint(self) -> u32 { get(self.0, 16, 12) }
    pub const fn set_awb_lpoint(&mut self, value: u32) { set(&mut self.0, 16, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AwbVscale(pub u32);

impl AwbVscale {
    pub const fn awb_bpoint(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_awb_bpoint(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn awb_tpoint(self) -> u32 { get(self.0, 16, 12) }
    pub const fn set_awb_tpoint(&mut self, value: u32) { set(&mut self.0, 16, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AwbThLum(pub u32);

impl AwbThLum {
    pub const fn awb_min_lum(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_awb_min_lum(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
    pub const fn awb_max_lum(self) -> u32 { get(self.0, 16, 10) }
    pub const fn set_awb_max_lum(&mut self, value: u32) { set(&mut self.0, 16, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AwbThRg(pub u32);

impl AwbThRg {
    pub const fn awb_min_rg(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_awb_min_rg(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
    pub const fn awb_max_rg(self) -> u32 { get(self.0, 16, 10) }
    pub const fn set_awb_max_rg(&mut self, value: u32) { set(&mut self.0, 16, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AwbThBg(pub u32);

impl AwbThBg {
    pub const fn awb_min_bg(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_awb_min_bg(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
    pub const fn awb_max_bg(self) -> u32 { get(self.0, 16, 10) }
    pub const fn set_awb_max_bg(&mut self, value: u32) { set(&mut self.0, 16, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Awb0WhiteCnt(pub u32);

impl Awb0WhiteCnt {
    pub const fn awb0_white_cnt(self) -> u32 { get(self.0, 0, 24) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Awb0AccR(pub u32);

impl Awb0AccR {
    pub const fn awb0_acc_r(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Awb0AccG(pub u32);

impl Awb0AccG {
    pub const fn awb0_acc_g(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Awb0AccB(pub u32);

impl Awb0AccB {
    pub const fn awb0_acc_b(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ColorCtrl(pub u32);

impl ColorCtrl {
    pub const fn color_saturation(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_color_saturation(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn color_hue(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_color_hue(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn color_contrast(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_color_contrast(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn color_brightness(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_color_brightness(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BlcValue(pub u32);

impl BlcValue {
    pub const fn blc_r3_value(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_blc_r3_value(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn blc_r2_value(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_blc_r2_value(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn blc_r1_value(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_blc_r1_value(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn blc_r0_value(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_blc_r0_value(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BlcCtrl0(pub u32);

impl BlcCtrl0 {
    pub const fn blc_r3_stretch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_blc_r3_stretch(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn blc_r2_stretch(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_blc_r2_stretch(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn blc_r1_stretch(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_blc_r1_stretch(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn blc_r0_stretch(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_blc_r0_stretch(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BlcCtrl1(pub u32);

impl BlcCtrl1 {
    pub const fn blc_window_top(self) -> u32 { get(self.0, 0, 11) }
    pub const fn set_blc_window_top(&mut self, value: u32) { set(&mut self.0, 0, 11, value) }
    pub const fn blc_window_left(self) -> u32 { get(self.0, 11, 11) }
    pub const fn set_blc_window_left(&mut self, value: u32) { set(&mut self.0, 11, 11, value) }
    pub const fn blc_window_vnum(self) -> u32 { get(self.0, 22, 4) }
    pub const fn set_blc_window_vnum(&mut self, value: u32) { set(&mut self.0, 22, 4, value) }
    pub const fn blc_window_hnum(self) -> u32 { get(self.0, 26, 4) }
    pub const fn set_blc_window_hnum(&mut self, value: u32) { set(&mut self.0, 26, 4, value) }
    pub const fn blc_filter_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_blc_filter_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BlcCtrl2(pub u32);

impl BlcCtrl2 {
    pub const fn blc_r3_th(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_blc_r3_th(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn blc_r2_th(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_blc_r2_th(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn blc_r1_th(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_blc_r1_th(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn blc_r0_th(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_blc_r0_th(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BlcMean(pub u32);

impl BlcMean {
    pub const fn blc_r3_mean(self) -> u32 { get(self.0, 0, 8) }
    pub const fn blc_r2_mean(self) -> u32 { get(self.0, 8, 8) }
    pub const fn blc_r1_mean(self) -> u32 { get(self.0, 16, 8) }
    pub const fn blc_r0_mean(self) -> u32 { get(self.0, 24, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HistMode(pub u32);

impl HistMode {
    pub const fn hist_mode(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_hist_mode(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HistCoeff(pub u32);

impl HistCoeff {
    pub const fn hist_coeff_b(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_hist_coeff_b(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn hist_coeff_g(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_hist_coeff_g(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn hist_coeff_r(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_hist_coeff_r(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HistOffs(pub u32);

impl HistOffs {
    pub const fn hist_y_offs(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_hist_y_offs(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn hist_x_offs(self) -> u32 { get(self.0, 16, 12) }
    pub const fn set_hist_x_offs(&mut self, value: u32) { set(&mut self.0, 16, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HistSize(pub u32);

impl HistSize {
    pub const fn hist_y_size(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_hist_y_size(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn hist_x_size(self) -> u32 { get(self.0, 16, 9) }
    pub const fn set_hist_x_size(&mut self, value: u32) { set(&mut self.0, 16, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HistSeg0(pub u32);

impl HistSeg0 {
    pub const fn hist_seg_3_4(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_hist_seg_3_4(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn hist_seg_2_3(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_hist_seg_2_3(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn hist_seg_1_2(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_hist_seg_1_2(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn hist_seg_0_1(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_hist_seg_0_1(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HistSeg1(pub u32);

impl HistSeg1 {
    pub const fn hist_seg_7_8(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_hist_seg_7_8(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn hist_seg_6_7(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_hist_seg_6_7(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn hist_seg_5_6(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_hist_seg_5_6(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn hist_seg_4_5(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_hist_seg_4_5(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HistSeg2(pub u32);

impl HistSeg2 {
    pub const fn hist_seg_11_12(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_hist_seg_11_12(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn hist_seg_10_11(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_hist_seg_10_11(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn hist_seg_9_10(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_hist_seg_9_10(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn hist_seg_8_9(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_hist_seg_8_9(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HistSeg3(pub u32);

impl HistSeg3 {
    pub const fn hist_seg_14_15(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_hist_seg_14_15(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn hist_seg_13_14(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_hist_seg_13_14(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn hist_seg_12_13(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_hist_seg_12_13(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HistWeight0(pub u32);

impl HistWeight0 {
    pub const fn hist_weight_03(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_hist_weight_03(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn hist_weight_02(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_hist_weight_02(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn hist_weight_01(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_hist_weight_01(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn hist_weight_00(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_hist_weight_00(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HistWeight1(pub u32);

impl HistWeight1 {
    pub const fn hist_weight_12(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_hist_weight_12(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn hist_weight_11(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_hist_weight_11(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn hist_weight_10(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_hist_weight_10(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn hist_weight_04(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_hist_weight_04(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HistWeight2(pub u32);

impl HistWeight2 {
    pub const fn hist_weight_21(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_hist_weight_21(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn hist_weight_20(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_hist_weight_20(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn hist_weight_14(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_hist_weight_14(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn hist_weight_13(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_hist_weight_13(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HistWeight3(pub u32);

impl HistWeight3 {
    pub const fn hist_weight_30(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_hist_weight_30(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn hist_weight_24(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_hist_weight_24(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn hist_weight_23(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_hist_weight_23(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn hist_weight_22(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_hist_weight_22(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HistWeight4(pub u32);

impl HistWeight4 {
    pub const fn hist_weight_34(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_hist_weight_34(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn hist_weight_33(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_hist_weight_33(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn hist_weight_32(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_hist_weight_32(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn hist_weight_31(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_hist_weight_31(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HistWeight5(pub u32);

impl HistWeight5 {
    pub const fn hist_weight_43(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_hist_weight_43(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn hist_weight_42(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_hist_weight_42(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn hist_weight_41(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_hist_weight_41(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn hist_weight_40(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_hist_weight_40(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HistWeight6(pub u32);

impl HistWeight6 {
    pub const fn hist_weight_44(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_hist_weight_44(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HistBin(pub u32);

impl HistBin {
    pub const fn hist_bin(self) -> u32 { get(self.0, 0, 17) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MemAuxCtrl0(pub u32);

impl MemAuxCtrl0 {
    pub const fn header_mem_aux_ctrl(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_header_mem_aux_ctrl(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
    pub const fn dpc_lut_mem_aux_ctrl(self) -> u32 { get(self.0, 16, 14) }
    pub const fn set_dpc_lut_mem_aux_ctrl(&mut self, value: u32) { set(&mut self.0, 16, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MemAuxCtrl1(pub u32);

impl MemAuxCtrl1 {
    pub const fn lsc_lut_r_gr_mem_aux_ctrl(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_lsc_lut_r_gr_mem_aux_ctrl(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
    pub const fn lsc_lut_gb_b_mem_aux_ctrl(self) -> u32 { get(self.0, 16, 14) }
    pub const fn set_lsc_lut_gb_b_mem_aux_ctrl(&mut self, value: u32) { set(&mut self.0, 16, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MemAuxCtrl2(pub u32);

impl MemAuxCtrl2 {
    pub const fn bf_matrix_mem_aux_ctrl(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_bf_matrix_mem_aux_ctrl(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
    pub const fn dpc_matrix_mem_aux_ctrl(self) -> u32 { get(self.0, 16, 14) }
    pub const fn set_dpc_matrix_mem_aux_ctrl(&mut self, value: u32) { set(&mut self.0, 16, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MemAuxCtrl3(pub u32);

impl MemAuxCtrl3 {
    pub const fn sharp_matrix_y_mem_aux_ctrl(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_sharp_matrix_y_mem_aux_ctrl(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
    pub const fn demosaic_matrix_mem_aux_ctrl(self) -> u32 { get(self.0, 16, 14) }
    pub const fn set_demosaic_matrix_mem_aux_ctrl(&mut self, value: u32) { set(&mut self.0, 16, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MemAuxCtrl4(pub u32);

impl MemAuxCtrl4 {
    pub const fn sharp_matrix_uv_mem_aux_ctrl(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_sharp_matrix_uv_mem_aux_ctrl(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct YuvFormat(pub u32);

impl YuvFormat {
    pub const fn yuv_mode(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_yuv_mode(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn yuv_range(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_yuv_range(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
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

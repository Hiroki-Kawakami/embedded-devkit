/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/ppa_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Ppa {
    address: usize,
}

impl Ppa {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn blend_clut_data(self, n: usize) -> Reg<BlendClutData, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x0 + n * 0x4) } }
    pub const fn clut_conf(self) -> Reg<ClutConf, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn sr_color_mode(self) -> Reg<SrColorMode, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn blend_color_mode(self) -> Reg<BlendColorMode, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn sr_byte_order(self) -> Reg<SrByteOrder, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn blend_byte_order(self) -> Reg<BlendByteOrder, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn blend_trans_mode(self) -> Reg<BlendTransMode, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn sr_fix_alpha(self) -> Reg<SrFixAlpha, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn blend_tx_size(self) -> Reg<BlendTxSize, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn blend_fix_alpha(self) -> Reg<BlendFixAlpha, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn blend_rgb(self) -> Reg<BlendRgb, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn blend_fix_pixel(self) -> Reg<BlendFixPixel, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn ck_fg_low(self) -> Reg<CkFgLow, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn ck_fg_high(self) -> Reg<CkFgHigh, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn ck_bg_low(self) -> Reg<CkBgLow, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn ck_bg_high(self) -> Reg<CkBgHigh, RW> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn ck_default(self) -> Reg<CkDefault, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn sr_scal_rotate(self) -> Reg<SrScalRotate, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn sr_mem_pd(self) -> Reg<SrMemPd, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn reg_conf(self) -> Reg<RegConf, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn clut_cnt(self) -> Reg<ClutCnt, R> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn blend_st(self) -> Reg<BlendSt, R> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn sr_param_err_st(self) -> Reg<SrParamErrSt, R> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn sr_status(self) -> Reg<SrStatus, R> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn eco_low(self) -> Reg<EcoLow, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn eco_high(self) -> Reg<EcoHigh, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn eco_cell_ctrl(self) -> Reg<EcoCellCtrl, RW> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn sram_ctrl(self) -> Reg<SramCtrl, RW> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x100) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BlendClutData(pub u32);

impl BlendClutData {
    pub const fn rdwr_word_blend_clut(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rdwr_word_blend_clut(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClutConf(pub u32);

impl ClutConf {
    pub const fn apb_fifo_mask(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_apb_fifo_mask(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn blend0_clut_mem_rst(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_blend0_clut_mem_rst(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn blend1_clut_mem_rst(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_blend1_clut_mem_rst(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn blend0_clut_mem_rdaddr_rst(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_blend0_clut_mem_rdaddr_rst(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn blend1_clut_mem_rdaddr_rst(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_blend1_clut_mem_rdaddr_rst(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn blend0_clut_mem_force_pd(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_blend0_clut_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn blend0_clut_mem_force_pu(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_blend0_clut_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn blend0_clut_mem_clk_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_blend0_clut_mem_clk_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn sr_eof_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_sr_eof_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn blend_eof_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_blend_eof_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn sr_param_cfg_err_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_sr_param_cfg_err_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn sr_eof_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn blend_eof_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn sr_param_cfg_err_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn sr_eof_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_sr_eof_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn blend_eof_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_blend_eof_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn sr_param_cfg_err_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_sr_param_cfg_err_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_sr_eof_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_blend_eof_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_sr_param_cfg_err_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SrColorMode(pub u32);

impl SrColorMode {
    pub const fn sr_rx_cm(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_sr_rx_cm(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn sr_tx_cm(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_sr_tx_cm(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn yuv_rx_range(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_yuv_rx_range(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn yuv_tx_range(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_yuv_tx_range(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn yuv2rgb_protocol(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_yuv2rgb_protocol(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn rgb2yuv_protocol(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_rgb2yuv_protocol(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BlendColorMode(pub u32);

impl BlendColorMode {
    pub const fn blend0_rx_cm(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_blend0_rx_cm(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn blend1_rx_cm(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_blend1_rx_cm(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn blend_tx_cm(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_blend_tx_cm(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SrByteOrder(pub u32);

impl SrByteOrder {
    pub const fn sr_rx_byte_swap_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_sr_rx_byte_swap_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn sr_rx_rgb_swap_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sr_rx_rgb_swap_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn sr_macro_bk_ro_bypass(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_sr_macro_bk_ro_bypass(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BlendByteOrder(pub u32);

impl BlendByteOrder {
    pub const fn blend0_rx_byte_swap_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_blend0_rx_byte_swap_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn blend1_rx_byte_swap_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_blend1_rx_byte_swap_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn blend0_rx_rgb_swap_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_blend0_rx_rgb_swap_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn blend1_rx_rgb_swap_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_blend1_rx_rgb_swap_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BlendTransMode(pub u32);

impl BlendTransMode {
    pub const fn blend_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_blend_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn blend_bypass(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_blend_bypass(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn blend_fix_pixel_fill_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_blend_fix_pixel_fill_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_blend_trans_mode_update(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn blend_rst(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_blend_rst(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SrFixAlpha(pub u32);

impl SrFixAlpha {
    pub const fn sr_rx_fix_alpha(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_sr_rx_fix_alpha(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn sr_rx_alpha_mod(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_sr_rx_alpha_mod(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn sr_rx_alpha_inv(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_sr_rx_alpha_inv(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BlendTxSize(pub u32);

impl BlendTxSize {
    pub const fn blend_hb(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_blend_hb(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
    pub const fn blend_vb(self) -> u32 { get(self.0, 14, 14) }
    pub const fn set_blend_vb(&mut self, value: u32) { set(&mut self.0, 14, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BlendFixAlpha(pub u32);

impl BlendFixAlpha {
    pub const fn blend0_rx_fix_alpha(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_blend0_rx_fix_alpha(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn blend1_rx_fix_alpha(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_blend1_rx_fix_alpha(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn blend0_rx_alpha_mod(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_blend0_rx_alpha_mod(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn blend1_rx_alpha_mod(self) -> u32 { get(self.0, 18, 2) }
    pub const fn set_blend1_rx_alpha_mod(&mut self, value: u32) { set(&mut self.0, 18, 2, value) }
    pub const fn blend0_rx_alpha_inv(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_blend0_rx_alpha_inv(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn blend1_rx_alpha_inv(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_blend1_rx_alpha_inv(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BlendRgb(pub u32);

impl BlendRgb {
    pub const fn blend1_rx_b(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_blend1_rx_b(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn blend1_rx_g(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_blend1_rx_g(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn blend1_rx_r(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_blend1_rx_r(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BlendFixPixel(pub u32);

impl BlendFixPixel {
    pub const fn blend_tx_fix_pixel(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_blend_tx_fix_pixel(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CkFgLow(pub u32);

impl CkFgLow {
    pub const fn colorkey_fg_b_low(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_colorkey_fg_b_low(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn colorkey_fg_g_low(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_colorkey_fg_g_low(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn colorkey_fg_r_low(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_colorkey_fg_r_low(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CkFgHigh(pub u32);

impl CkFgHigh {
    pub const fn colorkey_fg_b_high(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_colorkey_fg_b_high(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn colorkey_fg_g_high(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_colorkey_fg_g_high(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn colorkey_fg_r_high(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_colorkey_fg_r_high(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CkBgLow(pub u32);

impl CkBgLow {
    pub const fn colorkey_bg_b_low(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_colorkey_bg_b_low(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn colorkey_bg_g_low(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_colorkey_bg_g_low(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn colorkey_bg_r_low(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_colorkey_bg_r_low(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CkBgHigh(pub u32);

impl CkBgHigh {
    pub const fn colorkey_bg_b_high(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_colorkey_bg_b_high(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn colorkey_bg_g_high(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_colorkey_bg_g_high(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn colorkey_bg_r_high(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_colorkey_bg_r_high(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CkDefault(pub u32);

impl CkDefault {
    pub const fn colorkey_default_b(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_colorkey_default_b(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn colorkey_default_g(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_colorkey_default_g(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn colorkey_default_r(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_colorkey_default_r(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn colorkey_fg_bg_reverse(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_colorkey_fg_bg_reverse(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SrScalRotate(pub u32);

impl SrScalRotate {
    pub const fn sr_scal_x_int(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_sr_scal_x_int(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn sr_scal_x_frag(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_sr_scal_x_frag(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn sr_scal_y_int(self) -> u32 { get(self.0, 12, 8) }
    pub const fn set_sr_scal_y_int(&mut self, value: u32) { set(&mut self.0, 12, 8, value) }
    pub const fn sr_scal_y_frag(self) -> u32 { get(self.0, 20, 4) }
    pub const fn set_sr_scal_y_frag(&mut self, value: u32) { set(&mut self.0, 20, 4, value) }
    pub const fn sr_rotate_angle(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_sr_rotate_angle(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
    pub const fn scal_rotate_rst(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_scal_rotate_rst(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_scal_rotate_start(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn sr_mirror_x(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_sr_mirror_x(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn sr_mirror_y(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_sr_mirror_y(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SrMemPd(pub u32);

impl SrMemPd {
    pub const fn sr_mem_clk_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_sr_mem_clk_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn sr_mem_force_pd(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sr_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn sr_mem_force_pu(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_sr_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegConf(pub u32);

impl RegConf {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClutCnt(pub u32);

impl ClutCnt {
    pub const fn blend0_clut_cnt(self) -> u32 { get(self.0, 0, 9) }
    pub const fn blend1_clut_cnt(self) -> u32 { get(self.0, 9, 9) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BlendSt(pub u32);

impl BlendSt {
    pub const fn blend_size_diff_st(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SrParamErrSt(pub u32);

impl SrParamErrSt {
    pub const fn tx_dscr_vb_err_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn tx_dscr_hb_err_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn y_rx_scal_equal_0_err_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn rx_dscr_vb_err_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn ydst_len_too_samll_err_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn ydst_len_too_large_err_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn x_rx_scal_equal_0_err_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn rx_dscr_hb_err_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn xdst_len_too_samll_err_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn xdst_len_too_large_err_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn x_yuv420_rx_scale_err_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn y_yuv420_rx_scale_err_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn x_yuv420_tx_scale_err_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn y_yuv420_tx_scale_err_st(self) -> bool { get(self.0, 13, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SrStatus(pub u32);

impl SrStatus {
    pub const fn sr_rx_dscr_sample_state(self) -> u32 { get(self.0, 0, 2) }
    pub const fn sr_rx_scan_state(self) -> u32 { get(self.0, 2, 2) }
    pub const fn sr_tx_dscr_sample_state(self) -> u32 { get(self.0, 4, 2) }
    pub const fn sr_tx_scan_state(self) -> u32 { get(self.0, 6, 3) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EcoLow(pub u32);

impl EcoLow {
    pub const fn rnd_eco_low(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rnd_eco_low(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EcoHigh(pub u32);

impl EcoHigh {
    pub const fn rnd_eco_high(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rnd_eco_high(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EcoCellCtrl(pub u32);

impl EcoCellCtrl {
    pub const fn rdn_result(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn rdn_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rdn_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SramCtrl(pub u32);

impl SramCtrl {
    pub const fn mem_aux_ctrl(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_mem_aux_ctrl(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

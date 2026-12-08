/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/lcd_cam_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct LcdCam {
    address: usize,
}

impl LcdCam {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn lcd_clock(self) -> Reg<LcdClock, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn cam_ctrl(self) -> Reg<CamCtrl, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn cam_ctrl1(self) -> Reg<CamCtrl1, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn cam_rgb_yuv(self) -> Reg<CamRgbYuv, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn lcd_rgb_yuv(self) -> Reg<LcdRgbYuv, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn lcd_user(self) -> Reg<LcdUser, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn lcd_misc(self) -> Reg<LcdMisc, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn lcd_ctrl(self) -> Reg<LcdCtrl, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn lcd_ctrl1(self) -> Reg<LcdCtrl1, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn lcd_ctrl2(self) -> Reg<LcdCtrl2, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn lcd_first_cmd_val(self) -> Reg<LcdFirstCmdVal, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn lcd_latter_cmd_val(self) -> Reg<LcdLatterCmdVal, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn lcd_dly_mode_cfg1(self) -> Reg<LcdDlyModeCfg1, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn lcd_dly_mode_cfg2(self) -> Reg<LcdDlyModeCfg2, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn lc_dma_int_ena(self) -> Reg<LcDmaIntEna, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn lc_dma_int_raw(self) -> Reg<LcDmaIntRaw, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn lc_dma_int_st(self) -> Reg<LcDmaIntSt, R> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn lc_dma_int_clr(self) -> Reg<LcDmaIntClr, W> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn lc_reg_date(self) -> Reg<LcRegDate, RW> { unsafe { Reg::new(self.address + 0xfc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LcdClock(pub u32);

impl LcdClock {
    pub const fn lcd_clkcnt_n(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lcd_clkcnt_n(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn lcd_clk_equ_sysclk(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_lcd_clk_equ_sysclk(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn lcd_ck_idle_edge(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_lcd_ck_idle_edge(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn lcd_ck_out_edge(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_lcd_ck_out_edge(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn lcd_clkm_div_num(self) -> u32 { get(self.0, 9, 8) }
    pub const fn set_lcd_clkm_div_num(&mut self, value: u32) { set(&mut self.0, 9, 8, value) }
    pub const fn lcd_clkm_div_b(self) -> u32 { get(self.0, 17, 6) }
    pub const fn set_lcd_clkm_div_b(&mut self, value: u32) { set(&mut self.0, 17, 6, value) }
    pub const fn lcd_clkm_div_a(self) -> u32 { get(self.0, 23, 6) }
    pub const fn set_lcd_clkm_div_a(&mut self, value: u32) { set(&mut self.0, 23, 6, value) }
    pub const fn lcd_clk_sel(self) -> u32 { get(self.0, 29, 2) }
    pub const fn set_lcd_clk_sel(&mut self, value: u32) { set(&mut self.0, 29, 2, value) }
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CamCtrl(pub u32);

impl CamCtrl {
    pub const fn cam_stop_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cam_stop_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn cam_vsync_filter_thres(self) -> u32 { get(self.0, 1, 3) }
    pub const fn set_cam_vsync_filter_thres(&mut self, value: u32) { set(&mut self.0, 1, 3, value) }
    pub const fn cam_update_reg(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_cam_update_reg(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn cam_byte_order(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_cam_byte_order(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn cam_bit_order(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_cam_bit_order(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn cam_line_int_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_cam_line_int_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn cam_vs_eof_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_cam_vs_eof_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn cam_clkm_div_num(self) -> u32 { get(self.0, 9, 8) }
    pub const fn set_cam_clkm_div_num(&mut self, value: u32) { set(&mut self.0, 9, 8, value) }
    pub const fn cam_clkm_div_b(self) -> u32 { get(self.0, 17, 6) }
    pub const fn set_cam_clkm_div_b(&mut self, value: u32) { set(&mut self.0, 17, 6, value) }
    pub const fn cam_clkm_div_a(self) -> u32 { get(self.0, 23, 6) }
    pub const fn set_cam_clkm_div_a(&mut self, value: u32) { set(&mut self.0, 23, 6, value) }
    pub const fn cam_clk_sel(self) -> u32 { get(self.0, 29, 2) }
    pub const fn set_cam_clk_sel(&mut self, value: u32) { set(&mut self.0, 29, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CamCtrl1(pub u32);

impl CamCtrl1 {
    pub const fn cam_rec_data_bytelen(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_cam_rec_data_bytelen(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn cam_line_int_num(self) -> u32 { get(self.0, 16, 6) }
    pub const fn set_cam_line_int_num(&mut self, value: u32) { set(&mut self.0, 16, 6, value) }
    pub const fn cam_clk_inv(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_cam_clk_inv(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn cam_vsync_filter_en(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_cam_vsync_filter_en(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn cam_2byte_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_cam_2byte_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn cam_de_inv(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_cam_de_inv(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn cam_hsync_inv(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_cam_hsync_inv(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn cam_vsync_inv(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_cam_vsync_inv(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn cam_vh_de_mode_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_cam_vh_de_mode_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn cam_start(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_cam_start(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_cam_reset(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_cam_afifo_reset(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CamRgbYuv(pub u32);

impl CamRgbYuv {
    pub const fn cam_conv_8bits_data_inv(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_cam_conv_8bits_data_inv(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn cam_conv_yuv2yuv_mode(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_cam_conv_yuv2yuv_mode(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
    pub const fn cam_conv_yuv_mode(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_cam_conv_yuv_mode(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
    pub const fn cam_conv_protocol_mode(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_cam_conv_protocol_mode(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn cam_conv_data_out_mode(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_cam_conv_data_out_mode(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn cam_conv_data_in_mode(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_cam_conv_data_in_mode(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn cam_conv_mode_8bits_on(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_cam_conv_mode_8bits_on(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn cam_conv_trans_mode(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_cam_conv_trans_mode(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn cam_conv_enable(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_cam_conv_enable(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LcdRgbYuv(pub u32);

impl LcdRgbYuv {
    pub const fn lcd_conv_8bits_data_inv(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_lcd_conv_8bits_data_inv(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn lcd_conv_txtorx(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_lcd_conv_txtorx(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn lcd_conv_yuv2yuv_mode(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_lcd_conv_yuv2yuv_mode(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
    pub const fn lcd_conv_yuv_mode(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_lcd_conv_yuv_mode(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
    pub const fn lcd_conv_protocol_mode(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_lcd_conv_protocol_mode(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn lcd_conv_data_out_mode(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_lcd_conv_data_out_mode(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn lcd_conv_data_in_mode(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_lcd_conv_data_in_mode(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn lcd_conv_mode_8bits_on(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_lcd_conv_mode_8bits_on(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn lcd_conv_trans_mode(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_lcd_conv_trans_mode(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn lcd_conv_enable(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lcd_conv_enable(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LcdUser(pub u32);

impl LcdUser {
    pub const fn lcd_dout_cyclelen(self) -> u32 { get(self.0, 0, 13) }
    pub const fn set_lcd_dout_cyclelen(&mut self, value: u32) { set(&mut self.0, 0, 13, value) }
    pub const fn lcd_always_out_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_lcd_always_out_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn lcd_dout_byte_swizzle_mode(self) -> u32 { get(self.0, 14, 3) }
    pub const fn set_lcd_dout_byte_swizzle_mode(&mut self, value: u32) { set(&mut self.0, 14, 3, value) }
    pub const fn lcd_dout_byte_swizzle_enable(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_lcd_dout_byte_swizzle_enable(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn lcd_dout_bit_order(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_lcd_dout_bit_order(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn lcd_byte_mode(self) -> u32 { get(self.0, 19, 2) }
    pub const fn set_lcd_byte_mode(&mut self, value: u32) { set(&mut self.0, 19, 2, value) }
    pub const fn lcd_update_reg(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_lcd_update_reg(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn lcd_bit_order(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_lcd_bit_order(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn lcd_byte_order(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_lcd_byte_order(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn lcd_dout(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_lcd_dout(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn lcd_dummy(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_lcd_dummy(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn lcd_cmd(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_lcd_cmd(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn lcd_start(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_lcd_start(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_lcd_reset(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn lcd_dummy_cyclelen(self) -> u32 { get(self.0, 29, 2) }
    pub const fn set_lcd_dummy_cyclelen(&mut self, value: u32) { set(&mut self.0, 29, 2, value) }
    pub const fn lcd_cmd_2_cycle_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lcd_cmd_2_cycle_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LcdMisc(pub u32);

impl LcdMisc {
    pub const fn lcd_wire_mode(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_lcd_wire_mode(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn lcd_vfk_cyclelen(self) -> u32 { get(self.0, 6, 6) }
    pub const fn set_lcd_vfk_cyclelen(&mut self, value: u32) { set(&mut self.0, 6, 6, value) }
    pub const fn lcd_vbk_cyclelen(self) -> u32 { get(self.0, 12, 13) }
    pub const fn set_lcd_vbk_cyclelen(&mut self, value: u32) { set(&mut self.0, 12, 13, value) }
    pub const fn lcd_next_frame_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_lcd_next_frame_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn lcd_bk_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_lcd_bk_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_lcd_afifo_reset(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn lcd_cd_data_set(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_lcd_cd_data_set(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn lcd_cd_dummy_set(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_lcd_cd_dummy_set(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn lcd_cd_cmd_set(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_lcd_cd_cmd_set(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn lcd_cd_idle_edge(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lcd_cd_idle_edge(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LcdCtrl(pub u32);

impl LcdCtrl {
    pub const fn lcd_hb_front(self) -> u32 { get(self.0, 0, 11) }
    pub const fn set_lcd_hb_front(&mut self, value: u32) { set(&mut self.0, 0, 11, value) }
    pub const fn lcd_va_height(self) -> u32 { get(self.0, 11, 10) }
    pub const fn set_lcd_va_height(&mut self, value: u32) { set(&mut self.0, 11, 10, value) }
    pub const fn lcd_vt_height(self) -> u32 { get(self.0, 21, 10) }
    pub const fn set_lcd_vt_height(&mut self, value: u32) { set(&mut self.0, 21, 10, value) }
    pub const fn lcd_rgb_mode_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lcd_rgb_mode_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LcdCtrl1(pub u32);

impl LcdCtrl1 {
    pub const fn lcd_vb_front(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_lcd_vb_front(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn lcd_ha_width(self) -> u32 { get(self.0, 8, 12) }
    pub const fn set_lcd_ha_width(&mut self, value: u32) { set(&mut self.0, 8, 12, value) }
    pub const fn lcd_ht_width(self) -> u32 { get(self.0, 20, 12) }
    pub const fn set_lcd_ht_width(&mut self, value: u32) { set(&mut self.0, 20, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LcdCtrl2(pub u32);

impl LcdCtrl2 {
    pub const fn lcd_vsync_width(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_lcd_vsync_width(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn lcd_vsync_idle_pol(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_lcd_vsync_idle_pol(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn lcd_de_idle_pol(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_lcd_de_idle_pol(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn lcd_hs_blank_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_lcd_hs_blank_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn lcd_hsync_width(self) -> u32 { get(self.0, 16, 7) }
    pub const fn set_lcd_hsync_width(&mut self, value: u32) { set(&mut self.0, 16, 7, value) }
    pub const fn lcd_hsync_idle_pol(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_lcd_hsync_idle_pol(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn lcd_hsync_position(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_lcd_hsync_position(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LcdFirstCmdVal(pub u32);

impl LcdFirstCmdVal {
    pub const fn lcd_first_cmd_value(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_lcd_first_cmd_value(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LcdLatterCmdVal(pub u32);

impl LcdLatterCmdVal {
    pub const fn lcd_latter_cmd_value(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_lcd_latter_cmd_value(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LcdDlyModeCfg1(pub u32);

impl LcdDlyModeCfg1 {
    pub const fn dout16_mode(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_dout16_mode(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn dout17_mode(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_dout17_mode(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn dout18_mode(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_dout18_mode(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn dout19_mode(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_dout19_mode(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn dout20_mode(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_dout20_mode(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn dout21_mode(self) -> u32 { get(self.0, 10, 2) }
    pub const fn set_dout21_mode(&mut self, value: u32) { set(&mut self.0, 10, 2, value) }
    pub const fn dout22_mode(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_dout22_mode(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn dout23_mode(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_dout23_mode(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn lcd_cd_mode(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_lcd_cd_mode(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn lcd_de_mode(self) -> u32 { get(self.0, 18, 2) }
    pub const fn set_lcd_de_mode(&mut self, value: u32) { set(&mut self.0, 18, 2, value) }
    pub const fn lcd_hsync_mode(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_lcd_hsync_mode(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn lcd_vsync_mode(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_lcd_vsync_mode(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LcdDlyModeCfg2(pub u32);

impl LcdDlyModeCfg2 {
    pub const fn dout0_mode(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_dout0_mode(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn dout1_mode(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_dout1_mode(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn dout2_mode(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_dout2_mode(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn dout3_mode(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_dout3_mode(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn dout4_mode(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_dout4_mode(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn dout5_mode(self) -> u32 { get(self.0, 10, 2) }
    pub const fn set_dout5_mode(&mut self, value: u32) { set(&mut self.0, 10, 2, value) }
    pub const fn dout6_mode(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_dout6_mode(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn dout7_mode(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_dout7_mode(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn dout8_mode(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_dout8_mode(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn dout9_mode(self) -> u32 { get(self.0, 18, 2) }
    pub const fn set_dout9_mode(&mut self, value: u32) { set(&mut self.0, 18, 2, value) }
    pub const fn dout10_mode(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_dout10_mode(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn dout11_mode(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_dout11_mode(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
    pub const fn dout12_mode(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_dout12_mode(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
    pub const fn dout13_mode(self) -> u32 { get(self.0, 26, 2) }
    pub const fn set_dout13_mode(&mut self, value: u32) { set(&mut self.0, 26, 2, value) }
    pub const fn dout14_mode(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_dout14_mode(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
    pub const fn dout15_mode(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_dout15_mode(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LcDmaIntEna(pub u32);

impl LcDmaIntEna {
    pub const fn lcd_vsync_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lcd_vsync_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn lcd_trans_done_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_lcd_trans_done_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn cam_vsync_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_cam_vsync_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn cam_hs_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_cam_hs_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LcDmaIntRaw(pub u32);

impl LcDmaIntRaw {
    pub const fn lcd_vsync_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lcd_vsync_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn lcd_trans_done_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_lcd_trans_done_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn cam_vsync_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_cam_vsync_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn cam_hs_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_cam_hs_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LcDmaIntSt(pub u32);

impl LcDmaIntSt {
    pub const fn lcd_vsync_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn lcd_trans_done_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn cam_vsync_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn cam_hs_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LcDmaIntClr(pub u32);

impl LcDmaIntClr {
    pub const fn set_lcd_vsync_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_lcd_trans_done_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_cam_vsync_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_cam_hs_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LcRegDate(pub u32);

impl LcRegDate {
    pub const fn lc_date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_lc_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

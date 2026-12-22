/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as components/soc/esp32p4/register/hw_ver1/soc/jpeg_reg.h of
 * ESP-IDF v6.1 describes them.
 */

use devkit::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Jpeg {
    address: usize,
}

impl Jpeg {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn config(self) -> Reg<Config, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn dqt_info(self) -> Reg<DqtInfo, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn pic_size(self) -> Reg<PicSize, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn t0qnr(self) -> Reg<T0qnr, R> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn t1qnr(self) -> Reg<T1qnr, R> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn t2qnr(self) -> Reg<T2qnr, R> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn t3qnr(self) -> Reg<T3qnr, R> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn decode_conf(self) -> Reg<DecodeConf, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn c(self, n: usize) -> Reg<C, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x24 + n * 0x4) } }
    pub const fn dht_info(self) -> Reg<DhtInfo, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn status0(self) -> Reg<Status0, R> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn status2(self) -> Reg<Status2, R> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn status3(self) -> Reg<Status3, R> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn status4(self) -> Reg<Status4, R> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn dht_totlen_dc(self, n: usize) -> Reg<DhtTotlenDc, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x58 + n * 0x10) } }
    pub const fn dht_totlen_ac(self, n: usize) -> Reg<DhtTotlenAc, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x60 + n * 0x10) } }
    pub const fn dht_val_dc(self, n: usize) -> Reg<DhtValDc, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x5c + n * 0x10) } }
    pub const fn dht_val_ac(self, n: usize) -> Reg<DhtValAc, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x64 + n * 0x10) } }
    pub const fn dht_codemin_dc(self, n: usize) -> Reg<DhtCodeminDc, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x78 + n * 0x8) } }
    pub const fn dht_codemin_ac(self, n: usize) -> Reg<DhtCodeminAc, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x7c + n * 0x8) } }
    pub const fn decoder_status0(self) -> Reg<DecoderStatus0, R> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn decoder_status1(self) -> Reg<DecoderStatus1, R> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn decoder_status2(self) -> Reg<DecoderStatus2, R> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn decoder_status3(self) -> Reg<DecoderStatus3, R> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn decoder_status4(self) -> Reg<DecoderStatus4, R> { unsafe { Reg::new(self.address + 0x98) } }
    pub const fn decoder_status5(self) -> Reg<DecoderStatus5, RW> { unsafe { Reg::new(self.address + 0x9c) } }
    pub const fn status5(self) -> Reg<Status5, R> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn eco_low(self) -> Reg<EcoLow, RW> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn eco_high(self) -> Reg<EcoHigh, RW> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn sys(self) -> Reg<Sys, RW> { unsafe { Reg::new(self.address + 0xf8) } }
    pub const fn version(self) -> Reg<Version, RW> { unsafe { Reg::new(self.address + 0xfc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Config(pub u32);

impl Config {
    pub const fn set_fsm_rst(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_jpeg_start(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn qnr_presition(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_qnr_presition(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ff_check_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ff_check_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn sample_sel(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_sample_sel(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn dma_linklist_mode(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn debug_direct_out_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_debug_direct_out_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn qnr_fifo_sel(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_qnr_fifo_sel(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn lqnr_tbl_sel(self) -> u32 { get(self.0, 9, 2) }
    pub const fn set_lqnr_tbl_sel(&mut self, value: u32) { set(&mut self.0, 9, 2, value) }
    pub const fn cqnr_tbl_sel(self) -> u32 { get(self.0, 11, 2) }
    pub const fn set_cqnr_tbl_sel(&mut self, value: u32) { set(&mut self.0, 11, 2, value) }
    pub const fn color_space(self) -> u32 { get(self.0, 13, 2) }
    pub const fn set_color_space(&mut self, value: u32) { set(&mut self.0, 13, 2, value) }
    pub const fn dht_fifo_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_dht_fifo_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn mem_clk_force_on(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn jfif_ver(self) -> u32 { get(self.0, 17, 6) }
    pub const fn set_jfif_ver(&mut self, value: u32) { set(&mut self.0, 17, 6, value) }
    pub const fn decode_timeout_task_sel(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_decode_timeout_task_sel(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn soft_rst(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_soft_rst(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn fifo_rst(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_fifo_rst(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn pixel_rev(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_pixel_rev(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn tailer_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_tailer_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn pause_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_pause_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn mem_force_pd(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn mem_force_pu(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn mode(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_mode(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DqtInfo(pub u32);

impl DqtInfo {
    pub const fn t0_dqt_info(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_t0_dqt_info(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn t1_dqt_info(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_t1_dqt_info(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn t2_dqt_info(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_t2_dqt_info(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn t3_dqt_info(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_t3_dqt_info(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PicSize(pub u32);

impl PicSize {
    pub const fn va(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_va(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn ha(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_ha(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct T0qnr(pub u32);

impl T0qnr {
    pub const fn t0_qnr_val(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct T1qnr(pub u32);

impl T1qnr {
    pub const fn chrominance_qnr_val(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct T2qnr(pub u32);

impl T2qnr {
    pub const fn t2_qnr_val(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct T3qnr(pub u32);

impl T3qnr {
    pub const fn t3_qnr_val(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DecodeConf(pub u32);

impl DecodeConf {
    pub const fn restart_interval(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_restart_interval(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn component_num(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_component_num(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn sw_dht_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn sos_check_byte_num(self) -> u32 { get(self.0, 25, 2) }
    pub const fn set_sos_check_byte_num(&mut self, value: u32) { set(&mut self.0, 25, 2, value) }
    pub const fn rst_check_byte_num(self) -> u32 { get(self.0, 27, 2) }
    pub const fn set_rst_check_byte_num(&mut self, value: u32) { set(&mut self.0, 27, 2, value) }
    pub const fn multi_scan_err_check(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_multi_scan_err_check(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn dezigzag_ready_ctl(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_dezigzag_ready_ctl(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct C(pub u32);

impl C {
    pub const fn c_dqt_tbl_sel(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_c_dqt_tbl_sel(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn c_y_factor(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_c_y_factor(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn c_x_factor(self) -> u32 { get(self.0, 12, 4) }
    pub const fn set_c_x_factor(&mut self, value: u32) { set(&mut self.0, 12, 4, value) }
    pub const fn c_id(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_c_id(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DhtInfo(pub u32);

impl DhtInfo {
    pub const fn dc0_dht_id(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_dc0_dht_id(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn dc1_dht_id(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_dc1_dht_id(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn ac0_dht_id(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_ac0_dht_id(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn ac1_dht_id(self) -> u32 { get(self.0, 12, 4) }
    pub const fn set_ac1_dht_id(&mut self, value: u32) { set(&mut self.0, 12, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn done_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_done_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rle_parallel_err_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rle_parallel_err_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn cid_err_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_cid_err_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn c_dht_dc_id_err_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_c_dht_dc_id_err_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn c_dht_ac_id_err_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_c_dht_ac_id_err_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn c_dqt_id_err_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_c_dqt_id_err_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn rst_uxp_err_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_rst_uxp_err_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn rst_check_none_err_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_rst_check_none_err_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn rst_check_pos_err_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_rst_check_pos_err_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn out_eof_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_out_eof_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn sr_color_mode_err_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_sr_color_mode_err_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn dct_done_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_dct_done_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn bs_last_block_eof_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_bs_last_block_eof_int_raw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn scan_check_none_err_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_scan_check_none_err_int_raw(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn scan_check_pos_err_int_raw(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_scan_check_pos_err_int_raw(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn uxp_det_int_raw(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_uxp_det_int_raw(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn en_frame_eof_err_int_raw(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_en_frame_eof_err_int_raw(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn en_frame_eof_lack_int_raw(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_en_frame_eof_lack_int_raw(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn de_frame_eof_err_int_raw(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_de_frame_eof_err_int_raw(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn de_frame_eof_lack_int_raw(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_de_frame_eof_lack_int_raw(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn sos_unmatch_err_int_raw(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_sos_unmatch_err_int_raw(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn marker_err_fst_scan_int_raw(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_marker_err_fst_scan_int_raw(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn marker_err_other_scan_int_raw(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_marker_err_other_scan_int_raw(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn undet_int_raw(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_undet_int_raw(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn decode_timeout_int_raw(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_decode_timeout_int_raw(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn done_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_done_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rle_parallel_err_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rle_parallel_err_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn cid_err_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_cid_err_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn c_dht_dc_id_err_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_c_dht_dc_id_err_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn c_dht_ac_id_err_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_c_dht_ac_id_err_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn c_dqt_id_err_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_c_dqt_id_err_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn rst_uxp_err_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_rst_uxp_err_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn rst_check_none_err_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_rst_check_none_err_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn rst_check_pos_err_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_rst_check_pos_err_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn out_eof_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_out_eof_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn sr_color_mode_err_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_sr_color_mode_err_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn dct_done_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_dct_done_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn bs_last_block_eof_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_bs_last_block_eof_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn scan_check_none_err_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_scan_check_none_err_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn scan_check_pos_err_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_scan_check_pos_err_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn uxp_det_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_uxp_det_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn en_frame_eof_err_int_ena(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_en_frame_eof_err_int_ena(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn en_frame_eof_lack_int_ena(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_en_frame_eof_lack_int_ena(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn de_frame_eof_err_int_ena(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_de_frame_eof_err_int_ena(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn de_frame_eof_lack_int_ena(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_de_frame_eof_lack_int_ena(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn sos_unmatch_err_int_ena(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_sos_unmatch_err_int_ena(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn marker_err_fst_scan_int_ena(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_marker_err_fst_scan_int_ena(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn marker_err_other_scan_int_ena(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_marker_err_other_scan_int_ena(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn undet_int_ena(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_undet_int_ena(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn decode_timeout_int_ena(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_decode_timeout_int_ena(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn done_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn rle_parallel_err_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn cid_err_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn c_dht_dc_id_err_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn c_dht_ac_id_err_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn c_dqt_id_err_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn rst_uxp_err_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn rst_check_none_err_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn rst_check_pos_err_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn out_eof_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn sr_color_mode_err_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn dct_done_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn bs_last_block_eof_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn scan_check_none_err_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn scan_check_pos_err_int_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn uxp_det_int_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn en_frame_eof_err_int_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn en_frame_eof_lack_int_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn de_frame_eof_err_int_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn de_frame_eof_lack_int_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn sos_unmatch_err_int_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn marker_err_fst_scan_int_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn marker_err_other_scan_int_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn undet_int_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn decode_timeout_int_st(self) -> bool { get(self.0, 24, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_done_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_rle_parallel_err_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_cid_err_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_c_dht_dc_id_err_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_c_dht_ac_id_err_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_c_dqt_id_err_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_rst_uxp_err_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_rst_check_none_err_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_rst_check_pos_err_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_out_eof_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_sr_color_mode_err_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_dct_done_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_bs_last_block_eof_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_scan_check_none_err_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_scan_check_pos_err_int_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_uxp_det_int_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_en_frame_eof_err_int_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_en_frame_eof_lack_int_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_de_frame_eof_err_int_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_de_frame_eof_lack_int_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_sos_unmatch_err_int_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_marker_err_fst_scan_int_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_marker_err_other_scan_int_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_undet_int_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_decode_timeout_int_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status0(pub u32);

impl Status0 {
    pub const fn bitstream_eof_vld_cnt(self) -> u32 { get(self.0, 11, 6) }
    pub const fn dctout_zzscan_addr(self) -> u32 { get(self.0, 17, 6) }
    pub const fn qnrval_zzscan_addr(self) -> u32 { get(self.0, 23, 6) }
    pub const fn reg_state_yuv(self) -> u32 { get(self.0, 29, 3) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status2(pub u32);

impl Status2 {
    pub const fn source_pixel(self) -> u32 { get(self.0, 0, 24) }
    pub const fn last_block(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn last_mcu(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn last_dc(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn packfifo_ready(self) -> bool { get(self.0, 27, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status3(pub u32);

impl Status3 {
    pub const fn yo(self) -> u32 { get(self.0, 0, 9) }
    pub const fn y_ready(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn cbo(self) -> u32 { get(self.0, 10, 9) }
    pub const fn cb_ready(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn cro(self) -> u32 { get(self.0, 20, 9) }
    pub const fn cr_ready(self) -> bool { get(self.0, 29, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status4(pub u32);

impl Status4 {
    pub const fn hfm_bitstream(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DhtTotlenDc(pub u32);

impl DhtTotlenDc {
    pub const fn dht_totlen_dc(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DhtTotlenAc(pub u32);

impl DhtTotlenAc {
    pub const fn dht_totlen_ac(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DhtValDc(pub u32);

impl DhtValDc {
    pub const fn dht_val_dc(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DhtValAc(pub u32);

impl DhtValAc {
    pub const fn dht_val_ac(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DhtCodeminDc(pub u32);

impl DhtCodeminDc {
    pub const fn dht_codemin_dc(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DhtCodeminAc(pub u32);

impl DhtCodeminAc {
    pub const fn dht_codemin_ac(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DecoderStatus0(pub u32);

impl DecoderStatus0 {
    pub const fn decode_byte_cnt(self) -> u32 { get(self.0, 0, 26) }
    pub const fn header_dec_st(self) -> u32 { get(self.0, 26, 4) }
    pub const fn decode_sample_sel(self) -> u32 { get(self.0, 30, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DecoderStatus1(pub u32);

impl DecoderStatus1 {
    pub const fn encode_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn count_q(self) -> u32 { get(self.0, 16, 7) }
    pub const fn mcu_fsm_ready(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn decode_data(self) -> u32 { get(self.0, 24, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DecoderStatus2(pub u32);

impl DecoderStatus2 {
    pub const fn comp_block_num(self) -> u32 { get(self.0, 0, 26) }
    pub const fn scan_num(self) -> u32 { get(self.0, 26, 3) }
    pub const fn rst_check_wait(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn scan_check_wait(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn mcu_in_proc(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DecoderStatus3(pub u32);

impl DecoderStatus3 {
    pub const fn lookup_data(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DecoderStatus4(pub u32);

impl DecoderStatus4 {
    pub const fn block_eof_cnt(self) -> u32 { get(self.0, 0, 26) }
    pub const fn dezigzag_ready(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn de_frame_eof_check(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn de_dma2d_in_push(self) -> bool { get(self.0, 28, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DecoderStatus5(pub u32);

impl DecoderStatus5 {
    pub const fn idct_hfm_data(self) -> u32 { get(self.0, 0, 16) }
    pub const fn ns0(self) -> u32 { get(self.0, 16, 3) }
    pub const fn ns1(self) -> u32 { get(self.0, 19, 3) }
    pub const fn ns2(self) -> u32 { get(self.0, 22, 3) }
    pub const fn ns3(self) -> u32 { get(self.0, 25, 3) }
    pub const fn data_last_o(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn rdn_result(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn rdn_ena(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_rdn_ena(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status5(pub u32);

impl Status5 {
    pub const fn pic_block_num(self) -> u32 { get(self.0, 0, 24) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EcoLow(pub u32);

impl EcoLow {
    pub const fn rdn_eco_low(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rdn_eco_low(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EcoHigh(pub u32);

impl EcoHigh {
    pub const fn rdn_eco_high(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rdn_eco_high(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Sys(pub u32);

impl Sys {
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Version(pub u32);

impl Version {
    pub const fn jpeg_ver(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_jpeg_ver(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

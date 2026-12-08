/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/lp_i2s_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct LpI2s {
    address: usize,
}

impl LpI2s {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn vad_conf(self) -> Reg<VadConf, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn vad_result(self) -> Reg<VadResult, R> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn rx_mem_conf(self) -> Reg<RxMemConf, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn rx_conf(self) -> Reg<RxConf, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn rx_conf1(self) -> Reg<RxConf1, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn rx_tdm_ctrl(self) -> Reg<RxTdmCtrl, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn rx_timing(self) -> Reg<RxTiming, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn lc_hung_conf(self) -> Reg<LcHungConf, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn rxeof_num(self) -> Reg<RxeofNum, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn conf_sigle_data(self) -> Reg<ConfSigleData, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn rx_pdm_conf(self) -> Reg<RxPdmConf, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn eco_low(self) -> Reg<EcoLow, RW> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn eco_high(self) -> Reg<EcoHigh, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn eco_conf(self) -> Reg<EcoConf, RW> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn vad_param0(self) -> Reg<VadParam0, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn vad_param1(self) -> Reg<VadParam1, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn vad_param2(self) -> Reg<VadParam2, RW> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn vad_param3(self) -> Reg<VadParam3, RW> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn vad_param4(self) -> Reg<VadParam4, RW> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn vad_param5(self) -> Reg<VadParam5, RW> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn vad_param6(self) -> Reg<VadParam6, RW> { unsafe { Reg::new(self.address + 0x98) } }
    pub const fn vad_param7(self) -> Reg<VadParam7, RW> { unsafe { Reg::new(self.address + 0x9c) } }
    pub const fn vad_param8(self) -> Reg<VadParam8, RW> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn vad_ob0(self) -> Reg<VadOb0, R> { unsafe { Reg::new(self.address + 0xb0) } }
    pub const fn vad_ob1(self) -> Reg<VadOb1, R> { unsafe { Reg::new(self.address + 0xb4) } }
    pub const fn vad_ob2(self) -> Reg<VadOb2, R> { unsafe { Reg::new(self.address + 0xb8) } }
    pub const fn vad_ob3(self) -> Reg<VadOb3, R> { unsafe { Reg::new(self.address + 0xbc) } }
    pub const fn vad_ob4(self) -> Reg<VadOb4, R> { unsafe { Reg::new(self.address + 0xc0) } }
    pub const fn vad_ob5(self) -> Reg<VadOb5, R> { unsafe { Reg::new(self.address + 0xc4) } }
    pub const fn vad_ob6(self) -> Reg<VadOb6, R> { unsafe { Reg::new(self.address + 0xc8) } }
    pub const fn vad_ob7(self) -> Reg<VadOb7, R> { unsafe { Reg::new(self.address + 0xcc) } }
    pub const fn vad_ob8(self) -> Reg<VadOb8, R> { unsafe { Reg::new(self.address + 0xd0) } }
    pub const fn clk_gate(self) -> Reg<ClkGate, RW> { unsafe { Reg::new(self.address + 0xf8) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0xfc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VadConf(pub u32);

impl VadConf {
    pub const fn vad_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_vad_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_vad_reset(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_vad_force_start(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VadResult(pub u32);

impl VadResult {
    pub const fn vad_flag(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn energy_enough(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxMemConf(pub u32);

impl RxMemConf {
    pub const fn rx_mem_fifo_cnt(self) -> u32 { get(self.0, 0, 9) }
    pub const fn rx_mem_threshold(self) -> u32 { get(self.0, 9, 8) }
    pub const fn set_rx_mem_threshold(&mut self, value: u32) { set(&mut self.0, 9, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn rx_done_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rx_done_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rx_hung_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rx_hung_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rx_fifomem_udf_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rx_fifomem_udf_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn vad_done_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_vad_done_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn vad_reset_done_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_vad_reset_done_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn rx_mem_threshold_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_rx_mem_threshold_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn rx_done_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn rx_hung_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn rx_fifomem_udf_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn vad_done_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn vad_reset_done_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn rx_mem_threshold_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn rx_done_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rx_done_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rx_hung_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rx_hung_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rx_fifomem_udf_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rx_fifomem_udf_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn vad_done_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_vad_done_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn vad_reset_done_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_vad_reset_done_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn rx_mem_threshold_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_rx_mem_threshold_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_rx_done_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_rx_hung_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_rx_fifomem_udf_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_vad_done_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_vad_reset_done_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_rx_mem_threshold_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxConf(pub u32);

impl RxConf {
    pub const fn set_rx_reset(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_rx_fifo_reset(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rx_start(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rx_start(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn rx_slave_mod(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_rx_slave_mod(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_rx_fifomem_reset(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn rx_mono(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_rx_mono(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn rx_big_endian(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_rx_big_endian(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn rx_update(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_rx_update(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn rx_mono_fst_vld(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_rx_mono_fst_vld(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn rx_pcm_conf(self) -> u32 { get(self.0, 10, 2) }
    pub const fn set_rx_pcm_conf(&mut self, value: u32) { set(&mut self.0, 10, 2, value) }
    pub const fn rx_pcm_bypass(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_rx_pcm_bypass(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn rx_stop_mode(self) -> u32 { get(self.0, 13, 2) }
    pub const fn set_rx_stop_mode(&mut self, value: u32) { set(&mut self.0, 13, 2, value) }
    pub const fn rx_left_align(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_rx_left_align(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn rx_24_fill_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_rx_24_fill_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn rx_ws_idle_pol(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_rx_ws_idle_pol(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn rx_bit_order(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_rx_bit_order(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn rx_tdm_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_rx_tdm_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn rx_pdm_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_rx_pdm_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxConf1(pub u32);

impl RxConf1 {
    pub const fn rx_tdm_ws_width(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_rx_tdm_ws_width(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn rx_bck_div_num(self) -> u32 { get(self.0, 7, 6) }
    pub const fn set_rx_bck_div_num(&mut self, value: u32) { set(&mut self.0, 7, 6, value) }
    pub const fn rx_bits_mod(self) -> u32 { get(self.0, 13, 5) }
    pub const fn set_rx_bits_mod(&mut self, value: u32) { set(&mut self.0, 13, 5, value) }
    pub const fn rx_half_sample_bits(self) -> u32 { get(self.0, 18, 6) }
    pub const fn set_rx_half_sample_bits(&mut self, value: u32) { set(&mut self.0, 18, 6, value) }
    pub const fn rx_tdm_chan_bits(self) -> u32 { get(self.0, 24, 5) }
    pub const fn set_rx_tdm_chan_bits(&mut self, value: u32) { set(&mut self.0, 24, 5, value) }
    pub const fn rx_msb_shift(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_rx_msb_shift(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxTdmCtrl(pub u32);

impl RxTdmCtrl {
    pub const fn rx_tdm_pdm_chan0_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rx_tdm_pdm_chan0_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rx_tdm_pdm_chan1_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rx_tdm_pdm_chan1_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rx_tdm_tot_chan_num(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_rx_tdm_tot_chan_num(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxTiming(pub u32);

impl RxTiming {
    pub const fn rx_sd_in_dm(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_rx_sd_in_dm(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn rx_ws_out_dm(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_rx_ws_out_dm(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn rx_bck_out_dm(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_rx_bck_out_dm(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn rx_ws_in_dm(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_rx_ws_in_dm(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
    pub const fn rx_bck_in_dm(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_rx_bck_in_dm(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LcHungConf(pub u32);

impl LcHungConf {
    pub const fn lc_fifo_timeout(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_lc_fifo_timeout(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn lc_fifo_timeout_shift(self) -> u32 { get(self.0, 8, 3) }
    pub const fn set_lc_fifo_timeout_shift(&mut self, value: u32) { set(&mut self.0, 8, 3, value) }
    pub const fn lc_fifo_timeout_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_lc_fifo_timeout_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxeofNum(pub u32);

impl RxeofNum {
    pub const fn rx_eof_num(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_rx_eof_num(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ConfSigleData(pub u32);

impl ConfSigleData {
    pub const fn single_data(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_single_data(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxPdmConf(pub u32);

impl RxPdmConf {
    pub const fn rx_pdm2pcm_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_rx_pdm2pcm_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn rx_pdm_sinc_dsr_16_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_rx_pdm_sinc_dsr_16_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn rx_pdm2pcm_amplify_num(self) -> u32 { get(self.0, 21, 4) }
    pub const fn set_rx_pdm2pcm_amplify_num(&mut self, value: u32) { set(&mut self.0, 21, 4, value) }
    pub const fn rx_pdm_hp_bypass(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_rx_pdm_hp_bypass(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn rx_iir_hp_mult12_5(self) -> u32 { get(self.0, 26, 3) }
    pub const fn set_rx_iir_hp_mult12_5(&mut self, value: u32) { set(&mut self.0, 26, 3, value) }
    pub const fn rx_iir_hp_mult12_0(self) -> u32 { get(self.0, 29, 3) }
    pub const fn set_rx_iir_hp_mult12_0(&mut self, value: u32) { set(&mut self.0, 29, 3, value) }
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
pub struct EcoConf(pub u32);

impl EcoConf {
    pub const fn rdn_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rdn_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rdn_result(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VadParam0(pub u32);

impl VadParam0 {
    pub const fn param_min_energy(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_param_min_energy(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn param_init_frame_num(self) -> u32 { get(self.0, 16, 9) }
    pub const fn set_param_init_frame_num(&mut self, value: u32) { set(&mut self.0, 16, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VadParam1(pub u32);

impl VadParam1 {
    pub const fn param_min_speech_count(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_param_min_speech_count(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn param_max_speech_count(self) -> u32 { get(self.0, 4, 7) }
    pub const fn set_param_max_speech_count(&mut self, value: u32) { set(&mut self.0, 4, 7, value) }
    pub const fn param_hangover_speech(self) -> u32 { get(self.0, 11, 5) }
    pub const fn set_param_hangover_speech(&mut self, value: u32) { set(&mut self.0, 11, 5, value) }
    pub const fn param_hangover_silent(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_param_hangover_silent(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn param_max_offset(self) -> u32 { get(self.0, 24, 7) }
    pub const fn set_param_max_offset(&mut self, value: u32) { set(&mut self.0, 24, 7, value) }
    pub const fn param_skip_band_energy(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_param_skip_band_energy(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VadParam2(pub u32);

impl VadParam2 {
    pub const fn param_noise_amp_down(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_param_noise_amp_down(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn param_noise_amp_up(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_param_noise_amp_up(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VadParam3(pub u32);

impl VadParam3 {
    pub const fn param_noise_spe_up0(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_param_noise_spe_up0(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn param_noise_spe_up1(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_param_noise_spe_up1(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VadParam4(pub u32);

impl VadParam4 {
    pub const fn param_noise_spe_down(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_param_noise_spe_down(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn param_noise_mean_down(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_param_noise_mean_down(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VadParam5(pub u32);

impl VadParam5 {
    pub const fn param_noise_mean_up0(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_param_noise_mean_up0(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn param_noise_mean_up1(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_param_noise_mean_up1(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VadParam6(pub u32);

impl VadParam6 {
    pub const fn param_noise_std_fs_thsl(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_param_noise_std_fs_thsl(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn param_noise_std_fs_thsh(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_param_noise_std_fs_thsh(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VadParam7(pub u32);

impl VadParam7 {
    pub const fn param_thres_upd_base(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_param_thres_upd_base(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn param_thres_upd_vary(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_param_thres_upd_vary(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VadParam8(pub u32);

impl VadParam8 {
    pub const fn param_thres_upd_bdl(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_param_thres_upd_bdl(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn param_thres_upd_bdh(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_param_thres_upd_bdh(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn param_feature_burst(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_param_feature_burst(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VadOb0(pub u32);

impl VadOb0 {
    pub const fn speech_count_ob(self) -> u32 { get(self.0, 0, 8) }
    pub const fn silent_count_ob(self) -> u32 { get(self.0, 8, 8) }
    pub const fn max_signal0_ob(self) -> u32 { get(self.0, 16, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VadOb1(pub u32);

impl VadOb1 {
    pub const fn max_signal1_ob(self) -> u32 { get(self.0, 0, 16) }
    pub const fn max_signal2_ob(self) -> u32 { get(self.0, 16, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VadOb2(pub u32);

impl VadOb2 {
    pub const fn noise_amp_ob(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VadOb3(pub u32);

impl VadOb3 {
    pub const fn noise_mean_ob(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VadOb4(pub u32);

impl VadOb4 {
    pub const fn noise_std_ob(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VadOb5(pub u32);

impl VadOb5 {
    pub const fn offset_ob(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VadOb6(pub u32);

impl VadOb6 {
    pub const fn threshold_ob(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VadOb7(pub u32);

impl VadOb7 {
    pub const fn energy_low_ob(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VadOb8(pub u32);

impl VadOb8 {
    pub const fn energy_high_ob(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkGate(pub u32);

impl ClkGate {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn vad_cg_force_on(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_vad_cg_force_on(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rx_mem_cg_force_on(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rx_mem_cg_force_on(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn rx_reg_cg_force_on(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_rx_reg_cg_force_on(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

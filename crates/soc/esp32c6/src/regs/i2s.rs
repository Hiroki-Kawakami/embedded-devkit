/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/i2s_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct I2s {
    address: usize,
}

impl I2s {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn rx_conf(self) -> Reg<RxConf, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn tx_conf(self) -> Reg<TxConf, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn rx_conf1(self) -> Reg<RxConf1, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn tx_conf1(self) -> Reg<TxConf1, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn rx_clkm_conf(self) -> Reg<RxClkmConf, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn tx_clkm_conf(self) -> Reg<TxClkmConf, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn rx_clkm_div_conf(self) -> Reg<RxClkmDivConf, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn tx_clkm_div_conf(self) -> Reg<TxClkmDivConf, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn tx_pcm2pdm_conf(self) -> Reg<TxPcm2pdmConf, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn tx_pcm2pdm_conf1(self) -> Reg<TxPcm2pdmConf1, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn rx_tdm_ctrl(self) -> Reg<RxTdmCtrl, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn tx_tdm_ctrl(self) -> Reg<TxTdmCtrl, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn rx_timing(self) -> Reg<RxTiming, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn tx_timing(self) -> Reg<TxTiming, RW> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn lc_hung_conf(self) -> Reg<LcHungConf, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn rxeof_num(self) -> Reg<RxeofNum, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn conf_sigle_data(self) -> Reg<ConfSigleData, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn state(self) -> Reg<State, R> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn etm_conf(self) -> Reg<EtmConf, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x80) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn rx_done_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rx_done_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tx_done_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tx_done_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rx_hung_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rx_hung_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn tx_hung_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tx_hung_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn rx_done_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn tx_done_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn rx_hung_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn tx_hung_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn rx_done_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rx_done_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tx_done_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tx_done_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rx_hung_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rx_hung_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn tx_hung_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tx_hung_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_rx_done_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_tx_done_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_rx_hung_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_tx_hung_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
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
pub struct TxConf(pub u32);

impl TxConf {
    pub const fn set_tx_reset(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_tx_fifo_reset(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn tx_start(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_tx_start(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn tx_slave_mod(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tx_slave_mod(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn tx_mono(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_tx_mono(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn tx_chan_equal(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_tx_chan_equal(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn tx_big_endian(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_tx_big_endian(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn tx_update(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_tx_update(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn tx_mono_fst_vld(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_tx_mono_fst_vld(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn tx_pcm_conf(self) -> u32 { get(self.0, 10, 2) }
    pub const fn set_tx_pcm_conf(&mut self, value: u32) { set(&mut self.0, 10, 2, value) }
    pub const fn tx_pcm_bypass(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_tx_pcm_bypass(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn tx_stop_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_tx_stop_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn tx_left_align(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_tx_left_align(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn tx_24_fill_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_tx_24_fill_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn tx_ws_idle_pol(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_tx_ws_idle_pol(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn tx_bit_order(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_tx_bit_order(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn tx_tdm_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_tx_tdm_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn tx_pdm_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_tx_pdm_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn tx_chan_mod(self) -> u32 { get(self.0, 24, 3) }
    pub const fn set_tx_chan_mod(&mut self, value: u32) { set(&mut self.0, 24, 3, value) }
    pub const fn sig_loopback(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_sig_loopback(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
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
pub struct TxConf1(pub u32);

impl TxConf1 {
    pub const fn tx_tdm_ws_width(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_tx_tdm_ws_width(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn tx_bck_div_num(self) -> u32 { get(self.0, 7, 6) }
    pub const fn set_tx_bck_div_num(&mut self, value: u32) { set(&mut self.0, 7, 6, value) }
    pub const fn tx_bits_mod(self) -> u32 { get(self.0, 13, 5) }
    pub const fn set_tx_bits_mod(&mut self, value: u32) { set(&mut self.0, 13, 5, value) }
    pub const fn tx_half_sample_bits(self) -> u32 { get(self.0, 18, 6) }
    pub const fn set_tx_half_sample_bits(&mut self, value: u32) { set(&mut self.0, 18, 6, value) }
    pub const fn tx_tdm_chan_bits(self) -> u32 { get(self.0, 24, 5) }
    pub const fn set_tx_tdm_chan_bits(&mut self, value: u32) { set(&mut self.0, 24, 5, value) }
    pub const fn tx_msb_shift(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_tx_msb_shift(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn tx_bck_no_dly(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_tx_bck_no_dly(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxClkmConf(pub u32);

impl RxClkmConf {
    pub const fn rx_clkm_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_rx_clkm_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn rx_clk_active(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_rx_clk_active(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn rx_clk_sel(self) -> u32 { get(self.0, 27, 2) }
    pub const fn set_rx_clk_sel(&mut self, value: u32) { set(&mut self.0, 27, 2, value) }
    pub const fn mclk_sel(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_mclk_sel(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxClkmConf(pub u32);

impl TxClkmConf {
    pub const fn tx_clkm_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_tx_clkm_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn tx_clk_active(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_tx_clk_active(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn tx_clk_sel(self) -> u32 { get(self.0, 27, 2) }
    pub const fn set_tx_clk_sel(&mut self, value: u32) { set(&mut self.0, 27, 2, value) }
    pub const fn clk_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxClkmDivConf(pub u32);

impl RxClkmDivConf {
    pub const fn rx_clkm_div_z(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_rx_clkm_div_z(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn rx_clkm_div_y(self) -> u32 { get(self.0, 9, 9) }
    pub const fn set_rx_clkm_div_y(&mut self, value: u32) { set(&mut self.0, 9, 9, value) }
    pub const fn rx_clkm_div_x(self) -> u32 { get(self.0, 18, 9) }
    pub const fn set_rx_clkm_div_x(&mut self, value: u32) { set(&mut self.0, 18, 9, value) }
    pub const fn rx_clkm_div_yn1(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_rx_clkm_div_yn1(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxClkmDivConf(pub u32);

impl TxClkmDivConf {
    pub const fn tx_clkm_div_z(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_tx_clkm_div_z(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn tx_clkm_div_y(self) -> u32 { get(self.0, 9, 9) }
    pub const fn set_tx_clkm_div_y(&mut self, value: u32) { set(&mut self.0, 9, 9, value) }
    pub const fn tx_clkm_div_x(self) -> u32 { get(self.0, 18, 9) }
    pub const fn set_tx_clkm_div_x(&mut self, value: u32) { set(&mut self.0, 18, 9, value) }
    pub const fn tx_clkm_div_yn1(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_tx_clkm_div_yn1(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxPcm2pdmConf(pub u32);

impl TxPcm2pdmConf {
    pub const fn tx_pdm_hp_bypass(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tx_pdm_hp_bypass(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tx_pdm_sinc_osr2(self) -> u32 { get(self.0, 1, 4) }
    pub const fn set_tx_pdm_sinc_osr2(&mut self, value: u32) { set(&mut self.0, 1, 4, value) }
    pub const fn tx_pdm_prescale(self) -> u32 { get(self.0, 5, 8) }
    pub const fn set_tx_pdm_prescale(&mut self, value: u32) { set(&mut self.0, 5, 8, value) }
    pub const fn tx_pdm_hp_in_shift(self) -> u32 { get(self.0, 13, 2) }
    pub const fn set_tx_pdm_hp_in_shift(&mut self, value: u32) { set(&mut self.0, 13, 2, value) }
    pub const fn tx_pdm_lp_in_shift(self) -> u32 { get(self.0, 15, 2) }
    pub const fn set_tx_pdm_lp_in_shift(&mut self, value: u32) { set(&mut self.0, 15, 2, value) }
    pub const fn tx_pdm_sinc_in_shift(self) -> u32 { get(self.0, 17, 2) }
    pub const fn set_tx_pdm_sinc_in_shift(&mut self, value: u32) { set(&mut self.0, 17, 2, value) }
    pub const fn tx_pdm_sigmadelta_in_shift(self) -> u32 { get(self.0, 19, 2) }
    pub const fn set_tx_pdm_sigmadelta_in_shift(&mut self, value: u32) { set(&mut self.0, 19, 2, value) }
    pub const fn tx_pdm_sigmadelta_dither2(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_tx_pdm_sigmadelta_dither2(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn tx_pdm_sigmadelta_dither(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_tx_pdm_sigmadelta_dither(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn tx_pdm_dac_2out_en(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_tx_pdm_dac_2out_en(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn tx_pdm_dac_mode_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_tx_pdm_dac_mode_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn pcm2pdm_conv_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_pcm2pdm_conv_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxPcm2pdmConf1(pub u32);

impl TxPcm2pdmConf1 {
    pub const fn tx_pdm_fp(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_tx_pdm_fp(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
    pub const fn tx_pdm_fs(self) -> u32 { get(self.0, 10, 10) }
    pub const fn set_tx_pdm_fs(&mut self, value: u32) { set(&mut self.0, 10, 10, value) }
    pub const fn tx_iir_hp_mult12_5(self) -> u32 { get(self.0, 20, 3) }
    pub const fn set_tx_iir_hp_mult12_5(&mut self, value: u32) { set(&mut self.0, 20, 3, value) }
    pub const fn tx_iir_hp_mult12_0(self) -> u32 { get(self.0, 23, 3) }
    pub const fn set_tx_iir_hp_mult12_0(&mut self, value: u32) { set(&mut self.0, 23, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxTdmCtrl(pub u32);

impl RxTdmCtrl {
    pub const fn rx_tdm_pdm_chan0_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rx_tdm_pdm_chan0_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rx_tdm_pdm_chan1_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rx_tdm_pdm_chan1_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rx_tdm_pdm_chan2_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rx_tdm_pdm_chan2_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn rx_tdm_pdm_chan3_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_rx_tdm_pdm_chan3_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn rx_tdm_pdm_chan4_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_rx_tdm_pdm_chan4_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn rx_tdm_pdm_chan5_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_rx_tdm_pdm_chan5_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn rx_tdm_pdm_chan6_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_rx_tdm_pdm_chan6_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn rx_tdm_pdm_chan7_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_rx_tdm_pdm_chan7_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn rx_tdm_chan8_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_rx_tdm_chan8_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn rx_tdm_chan9_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_rx_tdm_chan9_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn rx_tdm_chan10_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_rx_tdm_chan10_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn rx_tdm_chan11_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_rx_tdm_chan11_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn rx_tdm_chan12_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_rx_tdm_chan12_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn rx_tdm_chan13_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_rx_tdm_chan13_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn rx_tdm_chan14_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_rx_tdm_chan14_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn rx_tdm_chan15_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_rx_tdm_chan15_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn rx_tdm_tot_chan_num(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_rx_tdm_tot_chan_num(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxTdmCtrl(pub u32);

impl TxTdmCtrl {
    pub const fn tx_tdm_chan0_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tx_tdm_chan0_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tx_tdm_chan1_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tx_tdm_chan1_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn tx_tdm_chan2_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_tx_tdm_chan2_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn tx_tdm_chan3_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tx_tdm_chan3_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn tx_tdm_chan4_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_tx_tdm_chan4_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn tx_tdm_chan5_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_tx_tdm_chan5_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn tx_tdm_chan6_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_tx_tdm_chan6_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn tx_tdm_chan7_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_tx_tdm_chan7_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn tx_tdm_chan8_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_tx_tdm_chan8_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn tx_tdm_chan9_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_tx_tdm_chan9_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn tx_tdm_chan10_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_tx_tdm_chan10_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn tx_tdm_chan11_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_tx_tdm_chan11_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn tx_tdm_chan12_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_tx_tdm_chan12_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn tx_tdm_chan13_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_tx_tdm_chan13_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn tx_tdm_chan14_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_tx_tdm_chan14_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn tx_tdm_chan15_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_tx_tdm_chan15_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn tx_tdm_tot_chan_num(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_tx_tdm_tot_chan_num(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn tx_tdm_skip_msk_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_tx_tdm_skip_msk_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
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
pub struct TxTiming(pub u32);

impl TxTiming {
    pub const fn tx_sd_out_dm(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_tx_sd_out_dm(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn tx_sd1_out_dm(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_tx_sd1_out_dm(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn tx_ws_out_dm(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_tx_ws_out_dm(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn tx_bck_out_dm(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_tx_bck_out_dm(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn tx_ws_in_dm(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_tx_ws_in_dm(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
    pub const fn tx_bck_in_dm(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_tx_bck_in_dm(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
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
pub struct State(pub u32);

impl State {
    pub const fn tx_idle(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EtmConf(pub u32);

impl EtmConf {
    pub const fn etm_tx_send_word_num(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_etm_tx_send_word_num(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
    pub const fn etm_rx_receive_word_num(self) -> u32 { get(self.0, 10, 10) }
    pub const fn set_etm_rx_receive_word_num(&mut self, value: u32) { set(&mut self.0, 10, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/rmt_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Rmt {
    address: usize,
}

impl Rmt {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn chdata(self, n: usize) -> Reg<Chdata, R> { assert!(n < 8); unsafe { Reg::new(self.address + 0x0 + n * 0x4) } }
    pub const fn ch0conf0(self) -> Reg<Ch0conf0, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn ch1conf0(self) -> Reg<Ch1conf0, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn ch2conf0(self) -> Reg<Ch2conf0, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn ch3conf0(self) -> Reg<Ch3conf0, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn ch4conf0(self) -> Reg<Ch4conf0, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn ch4conf1(self) -> Reg<Ch4conf1, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn ch5conf0(self) -> Reg<Ch5conf0, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn ch5conf1(self) -> Reg<Ch5conf1, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn ch6conf0(self) -> Reg<Ch6conf0, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn ch6conf1(self) -> Reg<Ch6conf1, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn ch7conf0(self) -> Reg<Ch7conf0, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn ch7conf1(self) -> Reg<Ch7conf1, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn ch0status(self) -> Reg<Ch0status, R> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn ch1status(self) -> Reg<Ch1status, R> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn ch2status(self) -> Reg<Ch2status, R> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn ch3status(self) -> Reg<Ch3status, R> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn ch4status(self) -> Reg<Ch4status, R> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn ch5status(self) -> Reg<Ch5status, R> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn ch6status(self) -> Reg<Ch6status, R> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn ch7status(self) -> Reg<Ch7status, R> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn chcarrier_duty(self, n: usize) -> Reg<ChcarrierDuty, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x80 + n * 0x4) } }
    pub const fn ch4_rx_carrier_rm(self) -> Reg<Ch4RxCarrierRm, RW> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn ch5_rx_carrier_rm(self) -> Reg<Ch5RxCarrierRm, RW> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn ch6_rx_carrier_rm(self) -> Reg<Ch6RxCarrierRm, RW> { unsafe { Reg::new(self.address + 0x98) } }
    pub const fn ch7_rx_carrier_rm(self) -> Reg<Ch7RxCarrierRm, RW> { unsafe { Reg::new(self.address + 0x9c) } }
    pub const fn ch_tx_lim(self, n: usize) -> Reg<ChTxLim, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0xa0 + n * 0x4) } }
    pub const fn ch4_rx_lim(self) -> Reg<Ch4RxLim, RW> { unsafe { Reg::new(self.address + 0xb0) } }
    pub const fn ch5_rx_lim(self) -> Reg<Ch5RxLim, RW> { unsafe { Reg::new(self.address + 0xb4) } }
    pub const fn ch6_rx_lim(self) -> Reg<Ch6RxLim, RW> { unsafe { Reg::new(self.address + 0xb8) } }
    pub const fn ch7_rx_lim(self) -> Reg<Ch7RxLim, RW> { unsafe { Reg::new(self.address + 0xbc) } }
    pub const fn sys_conf(self) -> Reg<SysConf, RW> { unsafe { Reg::new(self.address + 0xc0) } }
    pub const fn tx_sim(self) -> Reg<TxSim, RW> { unsafe { Reg::new(self.address + 0xc4) } }
    pub const fn ref_cnt_rst(self) -> Reg<RefCntRst, W> { unsafe { Reg::new(self.address + 0xc8) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0xcc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Chdata(pub u32);

impl Chdata {
    pub const fn chdata(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch0conf0(pub u32);

impl Ch0conf0 {
    pub const fn set_tx_start_ch0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_mem_rd_rst_ch0(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_apb_mem_rst_ch0(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn tx_conti_mode_ch0(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tx_conti_mode_ch0(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mem_tx_wrap_en_ch0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_mem_tx_wrap_en_ch0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn idle_out_lv_ch0(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_idle_out_lv_ch0(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn idle_out_en_ch0(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_idle_out_en_ch0(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn tx_stop_ch0(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_tx_stop_ch0(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn div_cnt_ch0(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_div_cnt_ch0(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn mem_size_ch0(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_mem_size_ch0(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn carrier_eff_en_ch0(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_carrier_eff_en_ch0(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn carrier_en_ch0(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_carrier_en_ch0(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn carrier_out_lv_ch0(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_carrier_out_lv_ch0(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_afifo_rst_ch0(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_conf_update_ch0(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch1conf0(pub u32);

impl Ch1conf0 {
    pub const fn set_tx_start_ch1(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_mem_rd_rst_ch1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_apb_mem_rst_ch1(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn tx_conti_mode_ch1(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tx_conti_mode_ch1(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mem_tx_wrap_en_ch1(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_mem_tx_wrap_en_ch1(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn idle_out_lv_ch1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_idle_out_lv_ch1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn idle_out_en_ch1(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_idle_out_en_ch1(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn tx_stop_ch1(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_tx_stop_ch1(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn div_cnt_ch1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_div_cnt_ch1(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn mem_size_ch1(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_mem_size_ch1(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn carrier_eff_en_ch1(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_carrier_eff_en_ch1(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn carrier_en_ch1(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_carrier_en_ch1(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn carrier_out_lv_ch1(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_carrier_out_lv_ch1(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_afifo_rst_ch1(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_conf_update_ch1(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch2conf0(pub u32);

impl Ch2conf0 {
    pub const fn set_tx_start_ch2(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_mem_rd_rst_ch2(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_apb_mem_rst_ch2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn tx_conti_mode_ch2(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tx_conti_mode_ch2(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mem_tx_wrap_en_ch2(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_mem_tx_wrap_en_ch2(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn idle_out_lv_ch2(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_idle_out_lv_ch2(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn idle_out_en_ch2(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_idle_out_en_ch2(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn tx_stop_ch2(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_tx_stop_ch2(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn div_cnt_ch2(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_div_cnt_ch2(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn mem_size_ch2(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_mem_size_ch2(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn carrier_eff_en_ch2(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_carrier_eff_en_ch2(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn carrier_en_ch2(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_carrier_en_ch2(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn carrier_out_lv_ch2(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_carrier_out_lv_ch2(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_afifo_rst_ch2(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_conf_update_ch2(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch3conf0(pub u32);

impl Ch3conf0 {
    pub const fn set_tx_start_ch3(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_mem_rd_rst_ch3(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_apb_mem_rst_ch3(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn tx_conti_mode_ch3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tx_conti_mode_ch3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mem_tx_wrap_en_ch3(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_mem_tx_wrap_en_ch3(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn idle_out_lv_ch3(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_idle_out_lv_ch3(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn idle_out_en_ch3(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_idle_out_en_ch3(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn tx_stop_ch3(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_tx_stop_ch3(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn div_cnt_ch3(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_div_cnt_ch3(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn mem_size_ch3(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_mem_size_ch3(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn carrier_eff_en_ch3(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_carrier_eff_en_ch3(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn carrier_en_ch3(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_carrier_en_ch3(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn carrier_out_lv_ch3(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_carrier_out_lv_ch3(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_afifo_rst_ch3(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_conf_update_ch3(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn dma_access_en_ch3(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_dma_access_en_ch3(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch4conf0(pub u32);

impl Ch4conf0 {
    pub const fn div_cnt_ch4(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_div_cnt_ch4(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn idle_thres_ch4(self) -> u32 { get(self.0, 8, 15) }
    pub const fn set_idle_thres_ch4(&mut self, value: u32) { set(&mut self.0, 8, 15, value) }
    pub const fn mem_size_ch4(self) -> u32 { get(self.0, 24, 4) }
    pub const fn set_mem_size_ch4(&mut self, value: u32) { set(&mut self.0, 24, 4, value) }
    pub const fn carrier_en_ch4(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_carrier_en_ch4(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn carrier_out_lv_ch4(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_carrier_out_lv_ch4(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch4conf1(pub u32);

impl Ch4conf1 {
    pub const fn rx_en_ch4(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rx_en_ch4(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_mem_wr_rst_ch4(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_apb_mem_rst_ch4(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn mem_owner_ch4(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_mem_owner_ch4(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn rx_filter_en_ch4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_rx_filter_en_ch4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn rx_filter_thres_ch4(self) -> u32 { get(self.0, 5, 8) }
    pub const fn set_rx_filter_thres_ch4(&mut self, value: u32) { set(&mut self.0, 5, 8, value) }
    pub const fn mem_rx_wrap_en_ch4(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_mem_rx_wrap_en_ch4(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_afifo_rst_ch4(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_conf_update_ch4(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch5conf0(pub u32);

impl Ch5conf0 {
    pub const fn div_cnt_ch5(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_div_cnt_ch5(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn idle_thres_ch5(self) -> u32 { get(self.0, 8, 15) }
    pub const fn set_idle_thres_ch5(&mut self, value: u32) { set(&mut self.0, 8, 15, value) }
    pub const fn mem_size_ch5(self) -> u32 { get(self.0, 24, 4) }
    pub const fn set_mem_size_ch5(&mut self, value: u32) { set(&mut self.0, 24, 4, value) }
    pub const fn carrier_en_ch5(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_carrier_en_ch5(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn carrier_out_lv_ch5(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_carrier_out_lv_ch5(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch5conf1(pub u32);

impl Ch5conf1 {
    pub const fn rx_en_ch5(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rx_en_ch5(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_mem_wr_rst_ch5(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_apb_mem_rst_ch5(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn mem_owner_ch5(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_mem_owner_ch5(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn rx_filter_en_ch5(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_rx_filter_en_ch5(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn rx_filter_thres_ch5(self) -> u32 { get(self.0, 5, 8) }
    pub const fn set_rx_filter_thres_ch5(&mut self, value: u32) { set(&mut self.0, 5, 8, value) }
    pub const fn mem_rx_wrap_en_ch5(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_mem_rx_wrap_en_ch5(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_afifo_rst_ch5(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_conf_update_ch5(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch6conf0(pub u32);

impl Ch6conf0 {
    pub const fn div_cnt_ch6(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_div_cnt_ch6(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn idle_thres_ch6(self) -> u32 { get(self.0, 8, 15) }
    pub const fn set_idle_thres_ch6(&mut self, value: u32) { set(&mut self.0, 8, 15, value) }
    pub const fn mem_size_ch6(self) -> u32 { get(self.0, 24, 4) }
    pub const fn set_mem_size_ch6(&mut self, value: u32) { set(&mut self.0, 24, 4, value) }
    pub const fn carrier_en_ch6(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_carrier_en_ch6(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn carrier_out_lv_ch6(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_carrier_out_lv_ch6(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch6conf1(pub u32);

impl Ch6conf1 {
    pub const fn rx_en_ch6(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rx_en_ch6(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_mem_wr_rst_ch6(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_apb_mem_rst_ch6(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn mem_owner_ch6(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_mem_owner_ch6(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn rx_filter_en_ch6(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_rx_filter_en_ch6(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn rx_filter_thres_ch6(self) -> u32 { get(self.0, 5, 8) }
    pub const fn set_rx_filter_thres_ch6(&mut self, value: u32) { set(&mut self.0, 5, 8, value) }
    pub const fn mem_rx_wrap_en_ch6(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_mem_rx_wrap_en_ch6(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_afifo_rst_ch6(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_conf_update_ch6(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch7conf0(pub u32);

impl Ch7conf0 {
    pub const fn div_cnt_ch7(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_div_cnt_ch7(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn idle_thres_ch7(self) -> u32 { get(self.0, 8, 15) }
    pub const fn set_idle_thres_ch7(&mut self, value: u32) { set(&mut self.0, 8, 15, value) }
    pub const fn dma_access_en_ch7(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_dma_access_en_ch7(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn mem_size_ch7(self) -> u32 { get(self.0, 24, 4) }
    pub const fn set_mem_size_ch7(&mut self, value: u32) { set(&mut self.0, 24, 4, value) }
    pub const fn carrier_en_ch7(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_carrier_en_ch7(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn carrier_out_lv_ch7(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_carrier_out_lv_ch7(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch7conf1(pub u32);

impl Ch7conf1 {
    pub const fn rx_en_ch7(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rx_en_ch7(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_mem_wr_rst_ch7(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_apb_mem_rst_ch7(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn mem_owner_ch7(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_mem_owner_ch7(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn rx_filter_en_ch7(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_rx_filter_en_ch7(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn rx_filter_thres_ch7(self) -> u32 { get(self.0, 5, 8) }
    pub const fn set_rx_filter_thres_ch7(&mut self, value: u32) { set(&mut self.0, 5, 8, value) }
    pub const fn mem_rx_wrap_en_ch7(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_mem_rx_wrap_en_ch7(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_afifo_rst_ch7(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_conf_update_ch7(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch0status(pub u32);

impl Ch0status {
    pub const fn mem_raddr_ex_ch0(self) -> u32 { get(self.0, 0, 10) }
    pub const fn apb_mem_waddr_ch0(self) -> u32 { get(self.0, 11, 10) }
    pub const fn state_ch0(self) -> u32 { get(self.0, 22, 3) }
    pub const fn mem_empty_ch0(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn apb_mem_wr_err_ch0(self) -> bool { get(self.0, 26, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch1status(pub u32);

impl Ch1status {
    pub const fn mem_raddr_ex_ch1(self) -> u32 { get(self.0, 0, 10) }
    pub const fn apb_mem_waddr_ch1(self) -> u32 { get(self.0, 11, 10) }
    pub const fn state_ch1(self) -> u32 { get(self.0, 22, 3) }
    pub const fn mem_empty_ch1(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn apb_mem_wr_err_ch1(self) -> bool { get(self.0, 26, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch2status(pub u32);

impl Ch2status {
    pub const fn mem_raddr_ex_ch2(self) -> u32 { get(self.0, 0, 10) }
    pub const fn apb_mem_waddr_ch2(self) -> u32 { get(self.0, 11, 10) }
    pub const fn state_ch2(self) -> u32 { get(self.0, 22, 3) }
    pub const fn mem_empty_ch2(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn apb_mem_wr_err_ch2(self) -> bool { get(self.0, 26, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch3status(pub u32);

impl Ch3status {
    pub const fn mem_raddr_ex_ch3(self) -> u32 { get(self.0, 0, 10) }
    pub const fn apb_mem_waddr_ch3(self) -> u32 { get(self.0, 11, 10) }
    pub const fn state_ch3(self) -> u32 { get(self.0, 22, 3) }
    pub const fn mem_empty_ch3(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn apb_mem_wr_err_ch3(self) -> bool { get(self.0, 26, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch4status(pub u32);

impl Ch4status {
    pub const fn mem_waddr_ex_ch4(self) -> u32 { get(self.0, 0, 10) }
    pub const fn apb_mem_raddr_ch4(self) -> u32 { get(self.0, 11, 10) }
    pub const fn state_ch4(self) -> u32 { get(self.0, 22, 3) }
    pub const fn mem_owner_err_ch4(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn mem_full_ch4(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn apb_mem_rd_err_ch4(self) -> bool { get(self.0, 27, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch5status(pub u32);

impl Ch5status {
    pub const fn mem_waddr_ex_ch5(self) -> u32 { get(self.0, 0, 10) }
    pub const fn apb_mem_raddr_ch5(self) -> u32 { get(self.0, 11, 10) }
    pub const fn state_ch5(self) -> u32 { get(self.0, 22, 3) }
    pub const fn mem_owner_err_ch5(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn mem_full_ch5(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn apb_mem_rd_err_ch5(self) -> bool { get(self.0, 27, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch6status(pub u32);

impl Ch6status {
    pub const fn mem_waddr_ex_ch6(self) -> u32 { get(self.0, 0, 10) }
    pub const fn apb_mem_raddr_ch6(self) -> u32 { get(self.0, 11, 10) }
    pub const fn state_ch6(self) -> u32 { get(self.0, 22, 3) }
    pub const fn mem_owner_err_ch6(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn mem_full_ch6(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn apb_mem_rd_err_ch6(self) -> bool { get(self.0, 27, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch7status(pub u32);

impl Ch7status {
    pub const fn mem_waddr_ex_ch7(self) -> u32 { get(self.0, 0, 10) }
    pub const fn apb_mem_raddr_ch7(self) -> u32 { get(self.0, 11, 10) }
    pub const fn state_ch7(self) -> u32 { get(self.0, 22, 3) }
    pub const fn mem_owner_err_ch7(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn mem_full_ch7(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn apb_mem_rd_err_ch7(self) -> bool { get(self.0, 27, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn ch0_tx_end_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch0_tx_end_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch1_tx_end_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch1_tx_end_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch2_tx_end_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ch2_tx_end_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ch3_tx_end_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ch3_tx_end_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ch0_err_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ch0_err_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ch1_err_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ch1_err_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ch2_err_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ch2_err_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ch3_err_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ch3_err_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ch0_tx_thr_event_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ch0_tx_thr_event_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ch1_tx_thr_event_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ch1_tx_thr_event_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ch2_tx_thr_event_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ch2_tx_thr_event_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ch3_tx_thr_event_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ch3_tx_thr_event_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ch0_tx_loop_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_ch0_tx_loop_int_raw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn ch1_tx_loop_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ch1_tx_loop_int_raw(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ch2_tx_loop_int_raw(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ch2_tx_loop_int_raw(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ch3_tx_loop_int_raw(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_ch3_tx_loop_int_raw(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn ch4_rx_end_int_raw(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ch4_rx_end_int_raw(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ch5_rx_end_int_raw(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_ch5_rx_end_int_raw(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn ch6_rx_end_int_raw(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_ch6_rx_end_int_raw(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn ch7_rx_end_int_raw(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_ch7_rx_end_int_raw(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn ch4_err_int_raw(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_ch4_err_int_raw(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn ch5_err_int_raw(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_ch5_err_int_raw(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn ch6_err_int_raw(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_ch6_err_int_raw(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn ch7_err_int_raw(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_ch7_err_int_raw(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn ch4_rx_thr_event_int_raw(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_ch4_rx_thr_event_int_raw(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn ch5_rx_thr_event_int_raw(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_ch5_rx_thr_event_int_raw(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn ch6_rx_thr_event_int_raw(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_ch6_rx_thr_event_int_raw(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn ch7_rx_thr_event_int_raw(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_ch7_rx_thr_event_int_raw(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn ch3_dma_access_fail_int_raw(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_ch3_dma_access_fail_int_raw(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn ch7_dma_access_fail_int_raw(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_ch7_dma_access_fail_int_raw(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn ch0_tx_end_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn ch1_tx_end_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn ch2_tx_end_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn ch3_tx_end_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn ch0_err_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn ch1_err_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn ch2_err_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn ch3_err_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn ch0_tx_thr_event_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn ch1_tx_thr_event_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn ch2_tx_thr_event_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn ch3_tx_thr_event_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn ch0_tx_loop_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn ch1_tx_loop_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn ch2_tx_loop_int_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn ch3_tx_loop_int_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn ch4_rx_end_int_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn ch5_rx_end_int_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn ch6_rx_end_int_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn ch7_rx_end_int_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn ch4_err_int_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn ch5_err_int_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn ch6_err_int_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn ch7_err_int_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn ch4_rx_thr_event_int_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn ch5_rx_thr_event_int_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn ch6_rx_thr_event_int_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn ch7_rx_thr_event_int_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn ch3_dma_access_fail_int_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn ch7_dma_access_fail_int_st(self) -> bool { get(self.0, 29, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn ch0_tx_end_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch0_tx_end_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch1_tx_end_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch1_tx_end_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch2_tx_end_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ch2_tx_end_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ch3_tx_end_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ch3_tx_end_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ch0_err_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ch0_err_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ch1_err_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ch1_err_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ch2_err_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ch2_err_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ch3_err_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ch3_err_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ch0_tx_thr_event_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ch0_tx_thr_event_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ch1_tx_thr_event_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ch1_tx_thr_event_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ch2_tx_thr_event_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ch2_tx_thr_event_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ch3_tx_thr_event_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ch3_tx_thr_event_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ch0_tx_loop_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_ch0_tx_loop_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn ch1_tx_loop_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ch1_tx_loop_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ch2_tx_loop_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ch2_tx_loop_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ch3_tx_loop_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_ch3_tx_loop_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn ch4_rx_end_int_ena(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ch4_rx_end_int_ena(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ch5_rx_end_int_ena(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_ch5_rx_end_int_ena(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn ch6_rx_end_int_ena(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_ch6_rx_end_int_ena(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn ch7_rx_end_int_ena(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_ch7_rx_end_int_ena(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn ch4_err_int_ena(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_ch4_err_int_ena(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn ch5_err_int_ena(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_ch5_err_int_ena(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn ch6_err_int_ena(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_ch6_err_int_ena(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn ch7_err_int_ena(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_ch7_err_int_ena(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn ch4_rx_thr_event_int_ena(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_ch4_rx_thr_event_int_ena(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn ch5_rx_thr_event_int_ena(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_ch5_rx_thr_event_int_ena(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn ch6_rx_thr_event_int_ena(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_ch6_rx_thr_event_int_ena(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn ch7_rx_thr_event_int_ena(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_ch7_rx_thr_event_int_ena(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn ch3_dma_access_fail_int_ena(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_ch3_dma_access_fail_int_ena(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn ch7_dma_access_fail_int_ena(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_ch7_dma_access_fail_int_ena(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_ch0_tx_end_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_ch1_tx_end_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_ch2_tx_end_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_ch3_tx_end_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_ch0_err_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_ch1_err_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_ch2_err_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_ch3_err_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_ch0_tx_thr_event_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_ch1_tx_thr_event_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_ch2_tx_thr_event_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_ch3_tx_thr_event_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_ch0_tx_loop_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_ch1_tx_loop_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_ch2_tx_loop_int_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_ch3_tx_loop_int_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_ch4_rx_end_int_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_ch5_rx_end_int_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_ch6_rx_end_int_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_ch7_rx_end_int_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_ch4_err_int_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_ch5_err_int_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_ch6_err_int_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_ch7_err_int_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_ch4_rx_thr_event_int_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_ch5_rx_thr_event_int_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_ch6_rx_thr_event_int_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_ch7_rx_thr_event_int_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_ch3_dma_access_fail_int_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_ch7_dma_access_fail_int_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChcarrierDuty(pub u32);

impl ChcarrierDuty {
    pub const fn carrier_low_ch(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_carrier_low_ch(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn carrier_high_ch(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_carrier_high_ch(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch4RxCarrierRm(pub u32);

impl Ch4RxCarrierRm {
    pub const fn carrier_low_thres_ch4(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_carrier_low_thres_ch4(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn carrier_high_thres_ch4(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_carrier_high_thres_ch4(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch5RxCarrierRm(pub u32);

impl Ch5RxCarrierRm {
    pub const fn carrier_low_thres_ch5(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_carrier_low_thres_ch5(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn carrier_high_thres_ch5(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_carrier_high_thres_ch5(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch6RxCarrierRm(pub u32);

impl Ch6RxCarrierRm {
    pub const fn carrier_low_thres_ch6(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_carrier_low_thres_ch6(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn carrier_high_thres_ch6(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_carrier_high_thres_ch6(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch7RxCarrierRm(pub u32);

impl Ch7RxCarrierRm {
    pub const fn carrier_low_thres_ch7(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_carrier_low_thres_ch7(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn carrier_high_thres_ch7(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_carrier_high_thres_ch7(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChTxLim(pub u32);

impl ChTxLim {
    pub const fn tx_lim_ch(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_tx_lim_ch(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn tx_loop_num_ch(self) -> u32 { get(self.0, 9, 10) }
    pub const fn set_tx_loop_num_ch(&mut self, value: u32) { set(&mut self.0, 9, 10, value) }
    pub const fn tx_loop_cnt_en_ch(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_tx_loop_cnt_en_ch(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_loop_count_reset_ch(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn loop_stop_en_ch(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_loop_stop_en_ch(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch4RxLim(pub u32);

impl Ch4RxLim {
    pub const fn rx_lim_ch4(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_rx_lim_ch4(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch5RxLim(pub u32);

impl Ch5RxLim {
    pub const fn rx_lim_ch5(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_rx_lim_ch5(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch6RxLim(pub u32);

impl Ch6RxLim {
    pub const fn rx_lim_ch6(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_rx_lim_ch6(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch7RxLim(pub u32);

impl Ch7RxLim {
    pub const fn rx_lim_ch7(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_rx_lim_ch7(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SysConf(pub u32);

impl SysConf {
    pub const fn apb_fifo_mask(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_apb_fifo_mask(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mem_clk_force_on(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mem_force_pd(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn mem_force_pu(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn sclk_div_num(self) -> u32 { get(self.0, 4, 8) }
    pub const fn set_sclk_div_num(&mut self, value: u32) { set(&mut self.0, 4, 8, value) }
    pub const fn sclk_div_a(self) -> u32 { get(self.0, 12, 6) }
    pub const fn set_sclk_div_a(&mut self, value: u32) { set(&mut self.0, 12, 6, value) }
    pub const fn sclk_div_b(self) -> u32 { get(self.0, 18, 6) }
    pub const fn set_sclk_div_b(&mut self, value: u32) { set(&mut self.0, 18, 6, value) }
    pub const fn sclk_sel(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_sclk_sel(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
    pub const fn sclk_active(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_sclk_active(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxSim(pub u32);

impl TxSim {
    pub const fn tx_sim_ch0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tx_sim_ch0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tx_sim_ch1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tx_sim_ch1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn tx_sim_ch2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_tx_sim_ch2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn tx_sim_ch3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tx_sim_ch3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn tx_sim_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_tx_sim_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RefCntRst(pub u32);

impl RefCntRst {
    pub const fn set_ref_cnt_rst_ch0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_ref_cnt_rst_ch1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_ref_cnt_rst_ch2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_ref_cnt_rst_ch3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_ref_cnt_rst_ch4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_ref_cnt_rst_ch5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_ref_cnt_rst_ch6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_ref_cnt_rst_ch7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/rmt_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Rmt {
    address: usize,
}

impl Rmt {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn chdata(self, n: usize) -> Reg<Chdata, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x0 + n * 0x4) } }
    pub const fn ch0conf0(self) -> Reg<Ch0conf0, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn ch1conf0(self) -> Reg<Ch1conf0, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn ch2conf0(self) -> Reg<Ch2conf0, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn chconf1(self, n: usize) -> Reg<Chconf1, RW> { assert!(2 <= n && n < 4); unsafe { Reg::new(self.address + 0x1c + (n - 2) * 0x8) } }
    pub const fn ch3conf0(self) -> Reg<Ch3conf0, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn ch0status(self) -> Reg<Ch0status, R> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn ch1status(self) -> Reg<Ch1status, R> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn ch2status(self) -> Reg<Ch2status, R> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn ch3status(self) -> Reg<Ch3status, R> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn chcarrier_duty(self, n: usize) -> Reg<ChcarrierDuty, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x48 + n * 0x4) } }
    pub const fn ch_rx_carrier_rm(self, n: usize) -> Reg<ChRxCarrierRm, RW> { assert!(2 <= n && n < 4); unsafe { Reg::new(self.address + 0x50 + (n - 2) * 0x4) } }
    pub const fn ch_tx_lim(self, n: usize) -> Reg<ChTxLim, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x58 + n * 0x4) } }
    pub const fn ch2_rx_lim(self) -> Reg<Ch2RxLim, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn ch3_rx_lim(self) -> Reg<Ch3RxLim, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn sys_conf(self) -> Reg<SysConf, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn tx_sim(self) -> Reg<TxSim, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn ref_cnt_rst(self) -> Reg<RefCntRst, W> { unsafe { Reg::new(self.address + 0x70) } }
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
    pub const fn mem_size_ch0(self) -> u32 { get(self.0, 16, 3) }
    pub const fn set_mem_size_ch0(&mut self, value: u32) { set(&mut self.0, 16, 3, value) }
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
    pub const fn mem_size_ch1(self) -> u32 { get(self.0, 16, 3) }
    pub const fn set_mem_size_ch1(&mut self, value: u32) { set(&mut self.0, 16, 3, value) }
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
    pub const fn div_cnt_ch2(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_div_cnt_ch2(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn idle_thres_ch2(self) -> u32 { get(self.0, 8, 15) }
    pub const fn set_idle_thres_ch2(&mut self, value: u32) { set(&mut self.0, 8, 15, value) }
    pub const fn mem_size_ch2(self) -> u32 { get(self.0, 23, 3) }
    pub const fn set_mem_size_ch2(&mut self, value: u32) { set(&mut self.0, 23, 3, value) }
    pub const fn carrier_en_ch2(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_carrier_en_ch2(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn carrier_out_lv_ch2(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_carrier_out_lv_ch2(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Chconf1(pub u32);

impl Chconf1 {
    pub const fn rx_en_ch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rx_en_ch(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_mem_wr_rst_ch(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_apb_mem_rst_ch(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn mem_owner_ch(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_mem_owner_ch(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn rx_filter_en_ch(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_rx_filter_en_ch(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn rx_filter_thres_ch(self) -> u32 { get(self.0, 5, 8) }
    pub const fn set_rx_filter_thres_ch(&mut self, value: u32) { set(&mut self.0, 5, 8, value) }
    pub const fn mem_rx_wrap_en_ch(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_mem_rx_wrap_en_ch(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_afifo_rst_ch(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_conf_update_ch(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch3conf0(pub u32);

impl Ch3conf0 {
    pub const fn div_cnt_ch3(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_div_cnt_ch3(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn idle_thres_ch3(self) -> u32 { get(self.0, 8, 15) }
    pub const fn set_idle_thres_ch3(&mut self, value: u32) { set(&mut self.0, 8, 15, value) }
    pub const fn mem_size_ch3(self) -> u32 { get(self.0, 23, 3) }
    pub const fn set_mem_size_ch3(&mut self, value: u32) { set(&mut self.0, 23, 3, value) }
    pub const fn carrier_en_ch3(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_carrier_en_ch3(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn carrier_out_lv_ch3(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_carrier_out_lv_ch3(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch0status(pub u32);

impl Ch0status {
    pub const fn mem_raddr_ex_ch0(self) -> u32 { get(self.0, 0, 9) }
    pub const fn state_ch0(self) -> u32 { get(self.0, 9, 3) }
    pub const fn apb_mem_waddr_ch0(self) -> u32 { get(self.0, 12, 9) }
    pub const fn apb_mem_rd_err_ch0(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn mem_empty_ch0(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn apb_mem_wr_err_ch0(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn apb_mem_raddr_ch0(self) -> u32 { get(self.0, 24, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch1status(pub u32);

impl Ch1status {
    pub const fn mem_raddr_ex_ch1(self) -> u32 { get(self.0, 0, 9) }
    pub const fn state_ch1(self) -> u32 { get(self.0, 9, 3) }
    pub const fn apb_mem_waddr_ch1(self) -> u32 { get(self.0, 12, 9) }
    pub const fn apb_mem_rd_err_ch1(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn mem_empty_ch1(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn apb_mem_wr_err_ch1(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn apb_mem_raddr_ch1(self) -> u32 { get(self.0, 24, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch2status(pub u32);

impl Ch2status {
    pub const fn mem_waddr_ex_ch2(self) -> u32 { get(self.0, 0, 9) }
    pub const fn apb_mem_raddr_ch2(self) -> u32 { get(self.0, 12, 9) }
    pub const fn state_ch2(self) -> u32 { get(self.0, 22, 3) }
    pub const fn mem_owner_err_ch2(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn mem_full_ch2(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn apb_mem_rd_err_ch2(self) -> bool { get(self.0, 27, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch3status(pub u32);

impl Ch3status {
    pub const fn mem_waddr_ex_ch3(self) -> u32 { get(self.0, 0, 9) }
    pub const fn apb_mem_raddr_ch3(self) -> u32 { get(self.0, 12, 9) }
    pub const fn state_ch3(self) -> u32 { get(self.0, 22, 3) }
    pub const fn mem_owner_err_ch3(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn mem_full_ch3(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn apb_mem_rd_err_ch3(self) -> bool { get(self.0, 27, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn ch0_tx_end_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch0_tx_end_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch1_tx_end_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch1_tx_end_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch2_rx_end_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ch2_rx_end_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ch3_rx_end_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ch3_rx_end_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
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
    pub const fn ch2_rx_thr_event_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ch2_rx_thr_event_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ch3_rx_thr_event_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ch3_rx_thr_event_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ch0_tx_loop_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_ch0_tx_loop_int_raw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn ch1_tx_loop_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ch1_tx_loop_int_raw(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn ch0_tx_end_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn ch1_tx_end_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn ch2_rx_end_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn ch3_rx_end_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn ch0_err_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn ch1_err_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn ch2_err_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn ch3_err_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn ch0_tx_thr_event_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn ch1_tx_thr_event_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn ch2_rx_thr_event_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn ch3_rx_thr_event_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn ch0_tx_loop_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn ch1_tx_loop_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn ch0_tx_end_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch0_tx_end_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch1_tx_end_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch1_tx_end_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch2_rx_end_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ch2_rx_end_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ch3_rx_end_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ch3_rx_end_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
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
    pub const fn ch2_rx_thr_event_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ch2_rx_thr_event_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ch3_rx_thr_event_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ch3_rx_thr_event_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ch0_tx_loop_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_ch0_tx_loop_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn ch1_tx_loop_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ch1_tx_loop_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_ch0_tx_end_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_ch1_tx_end_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_ch2_rx_end_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_ch3_rx_end_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_ch0_err_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_ch1_err_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_ch2_err_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_ch3_err_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_ch0_tx_thr_event_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_ch1_tx_thr_event_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_ch2_rx_thr_event_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_ch3_rx_thr_event_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_ch0_tx_loop_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_ch1_tx_loop_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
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
pub struct ChRxCarrierRm(pub u32);

impl ChRxCarrierRm {
    pub const fn carrier_low_thres_ch(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_carrier_low_thres_ch(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn carrier_high_thres_ch(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_carrier_high_thres_ch(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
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
pub struct Ch2RxLim(pub u32);

impl Ch2RxLim {
    pub const fn rmt_rx_lim_ch2(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_rmt_rx_lim_ch2(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ch3RxLim(pub u32);

impl Ch3RxLim {
    pub const fn rmt_rx_lim_ch2(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_rmt_rx_lim_ch2(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SysConf(pub u32);

impl SysConf {
    pub const fn apb_fifo_mask(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_apb_fifo_mask(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mem_clk_force_on(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rmt_mem_force_pd(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rmt_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn rmt_mem_force_pu(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_rmt_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn rmt_sclk_div_num(self) -> u32 { get(self.0, 4, 8) }
    pub const fn set_rmt_sclk_div_num(&mut self, value: u32) { set(&mut self.0, 4, 8, value) }
    pub const fn rmt_sclk_div_a(self) -> u32 { get(self.0, 12, 6) }
    pub const fn set_rmt_sclk_div_a(&mut self, value: u32) { set(&mut self.0, 12, 6, value) }
    pub const fn rmt_sclk_div_b(self) -> u32 { get(self.0, 18, 6) }
    pub const fn set_rmt_sclk_div_b(&mut self, value: u32) { set(&mut self.0, 18, 6, value) }
    pub const fn rmt_sclk_sel(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_rmt_sclk_sel(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
    pub const fn rmt_sclk_active(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_rmt_sclk_active(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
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
    pub const fn tx_sim_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_tx_sim_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RefCntRst(pub u32);

impl RefCntRst {
    pub const fn set_ref_cnt_rst_ch0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_ref_cnt_rst_ch1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_ref_cnt_rst_ch2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_ref_cnt_rst_ch3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn rmt_date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_rmt_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

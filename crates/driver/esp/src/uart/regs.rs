/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/uart_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Uart {
    address: usize,
}

impl Uart {
    pub const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn fifo(self) -> Reg<Fifo, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn clkdiv_sync(self) -> Reg<ClkdivSync, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn rx_filt(self) -> Reg<RxFilt, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn status(self) -> Reg<Status, R> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn conf0_sync(self) -> Reg<Conf0Sync, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn conf1(self) -> Reg<Conf1, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn hwfc_conf_sync(self) -> Reg<HwfcConfSync, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn sleep_conf0(self) -> Reg<SleepConf0, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn sleep_conf1(self) -> Reg<SleepConf1, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn sleep_conf2(self) -> Reg<SleepConf2, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn swfc_conf0_sync(self) -> Reg<SwfcConf0Sync, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn swfc_conf1(self) -> Reg<SwfcConf1, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn txbrk_conf_sync(self) -> Reg<TxbrkConfSync, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn idle_conf_sync(self) -> Reg<IdleConfSync, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn rs485_conf_sync(self) -> Reg<Rs485ConfSync, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn at_cmd_precnt_sync(self) -> Reg<AtCmdPrecntSync, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn at_cmd_postcnt_sync(self) -> Reg<AtCmdPostcntSync, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn at_cmd_gaptout_sync(self) -> Reg<AtCmdGaptoutSync, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn at_cmd_char_sync(self) -> Reg<AtCmdCharSync, RW> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn mem_conf(self) -> Reg<MemConf, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn tout_conf_sync(self) -> Reg<ToutConfSync, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn mem_tx_status(self) -> Reg<MemTxStatus, R> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn mem_rx_status(self) -> Reg<MemRxStatus, R> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn fsm_status(self) -> Reg<FsmStatus, R> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn pospulse(self) -> Reg<Pospulse, R> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn negpulse(self) -> Reg<Negpulse, R> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn lowpulse(self) -> Reg<Lowpulse, R> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn highpulse(self) -> Reg<Highpulse, R> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn rxd_cnt(self) -> Reg<RxdCnt, R> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn clk_conf(self) -> Reg<ClkConf, RW> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn afifo_status(self) -> Reg<AfifoStatus, R> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn reg_update(self) -> Reg<RegUpdate, RW> { unsafe { Reg::new(self.address + 0x98) } }
    pub const fn id(self) -> Reg<Id, RW> { unsafe { Reg::new(self.address + 0x9c) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Fifo(pub u32);

impl Fifo {
    pub const fn rxfifo_rd_byte(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_rxfifo_rd_byte(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn rxfifo_full_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rxfifo_full_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn txfifo_empty_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_txfifo_empty_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn parity_err_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_parity_err_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn frm_err_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_frm_err_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn rxfifo_ovf_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_rxfifo_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn dsr_chg_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_dsr_chg_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn cts_chg_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_cts_chg_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn brk_det_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_brk_det_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn rxfifo_tout_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_rxfifo_tout_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn sw_xon_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_sw_xon_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn sw_xoff_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_sw_xoff_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn glitch_det_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_glitch_det_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn tx_brk_done_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_tx_brk_done_int_raw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn tx_brk_idle_done_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_tx_brk_idle_done_int_raw(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn tx_done_int_raw(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_tx_done_int_raw(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn rs485_parity_err_int_raw(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_rs485_parity_err_int_raw(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn rs485_frm_err_int_raw(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_rs485_frm_err_int_raw(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn rs485_clash_int_raw(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_rs485_clash_int_raw(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn at_cmd_char_det_int_raw(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_at_cmd_char_det_int_raw(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn wakeup_int_raw(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_wakeup_int_raw(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn rxfifo_full_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn txfifo_empty_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn parity_err_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn frm_err_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn rxfifo_ovf_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn dsr_chg_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn cts_chg_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn brk_det_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn rxfifo_tout_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn sw_xon_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn sw_xoff_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn glitch_det_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn tx_brk_done_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn tx_brk_idle_done_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn tx_done_int_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn rs485_parity_err_int_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn rs485_frm_err_int_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn rs485_clash_int_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn at_cmd_char_det_int_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn wakeup_int_st(self) -> bool { get(self.0, 19, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn rxfifo_full_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rxfifo_full_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn txfifo_empty_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_txfifo_empty_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn parity_err_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_parity_err_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn frm_err_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_frm_err_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn rxfifo_ovf_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_rxfifo_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn dsr_chg_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_dsr_chg_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn cts_chg_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_cts_chg_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn brk_det_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_brk_det_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn rxfifo_tout_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_rxfifo_tout_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn sw_xon_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_sw_xon_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn sw_xoff_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_sw_xoff_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn glitch_det_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_glitch_det_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn tx_brk_done_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_tx_brk_done_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn tx_brk_idle_done_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_tx_brk_idle_done_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn tx_done_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_tx_done_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn rs485_parity_err_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_rs485_parity_err_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn rs485_frm_err_int_ena(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_rs485_frm_err_int_ena(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn rs485_clash_int_ena(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_rs485_clash_int_ena(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn at_cmd_char_det_int_ena(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_at_cmd_char_det_int_ena(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn wakeup_int_ena(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_wakeup_int_ena(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_rxfifo_full_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_txfifo_empty_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_parity_err_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_frm_err_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_rxfifo_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_dsr_chg_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_cts_chg_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_brk_det_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_rxfifo_tout_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_sw_xon_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_sw_xoff_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_glitch_det_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_tx_brk_done_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_tx_brk_idle_done_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_tx_done_int_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_rs485_parity_err_int_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_rs485_frm_err_int_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_rs485_clash_int_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_at_cmd_char_det_int_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_wakeup_int_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkdivSync(pub u32);

impl ClkdivSync {
    pub const fn clkdiv(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_clkdiv(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn clkdiv_frag(self) -> u32 { get(self.0, 20, 4) }
    pub const fn set_clkdiv_frag(&mut self, value: u32) { set(&mut self.0, 20, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxFilt(pub u32);

impl RxFilt {
    pub const fn glitch_filt(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_glitch_filt(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn glitch_filt_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_glitch_filt_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status(pub u32);

impl Status {
    pub const fn rxfifo_cnt(self) -> u32 { get(self.0, 0, 8) }
    pub const fn dsrn(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn ctsn(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn rxd(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn txfifo_cnt(self) -> u32 { get(self.0, 16, 8) }
    pub const fn dtrn(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn rtsn(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn txd(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Conf0Sync(pub u32);

impl Conf0Sync {
    pub const fn parity(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_parity(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn parity_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_parity_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn bit_num(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_bit_num(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn stop_bit_num(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_stop_bit_num(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn txd_brk(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_txd_brk(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn irda_dplx(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_irda_dplx(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn irda_tx_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_irda_tx_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn irda_wctl(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_irda_wctl(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn irda_tx_inv(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_irda_tx_inv(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn irda_rx_inv(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_irda_rx_inv(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn loopback(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_loopback(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn tx_flow_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_tx_flow_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn irda_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_irda_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn rxd_inv(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_rxd_inv(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn txd_inv(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_txd_inv(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn dis_rx_dat_ovf(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_dis_rx_dat_ovf(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn err_wr_mask(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_err_wr_mask(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn autobaud_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_autobaud_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn mem_clk_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_mem_clk_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn sw_rts(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_sw_rts(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn rxfifo_rst(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_rxfifo_rst(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn txfifo_rst(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_txfifo_rst(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Conf1(pub u32);

impl Conf1 {
    pub const fn rxfifo_full_thrhd(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_rxfifo_full_thrhd(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn txfifo_empty_thrhd(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_txfifo_empty_thrhd(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn cts_inv(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_cts_inv(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn dsr_inv(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_dsr_inv(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn rts_inv(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_rts_inv(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn dtr_inv(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_dtr_inv(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn sw_dtr(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_sw_dtr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn clk_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HwfcConfSync(pub u32);

impl HwfcConfSync {
    pub const fn rx_flow_thrhd(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_rx_flow_thrhd(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn rx_flow_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_rx_flow_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SleepConf0(pub u32);

impl SleepConf0 {
    pub const fn wk_char1(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_wk_char1(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn wk_char2(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_wk_char2(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn wk_char3(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_wk_char3(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn wk_char4(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_wk_char4(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SleepConf1(pub u32);

impl SleepConf1 {
    pub const fn wk_char0(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_wk_char0(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SleepConf2(pub u32);

impl SleepConf2 {
    pub const fn active_threshold(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_active_threshold(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
    pub const fn rx_wake_up_thrhd(self) -> u32 { get(self.0, 10, 8) }
    pub const fn set_rx_wake_up_thrhd(&mut self, value: u32) { set(&mut self.0, 10, 8, value) }
    pub const fn wk_char_num(self) -> u32 { get(self.0, 18, 3) }
    pub const fn set_wk_char_num(&mut self, value: u32) { set(&mut self.0, 18, 3, value) }
    pub const fn wk_char_mask(self) -> u32 { get(self.0, 21, 5) }
    pub const fn set_wk_char_mask(&mut self, value: u32) { set(&mut self.0, 21, 5, value) }
    pub const fn wk_mode_sel(self) -> u32 { get(self.0, 26, 2) }
    pub const fn set_wk_mode_sel(&mut self, value: u32) { set(&mut self.0, 26, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SwfcConf0Sync(pub u32);

impl SwfcConf0Sync {
    pub const fn xon_char(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_xon_char(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn xoff_char(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_xoff_char(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn xon_xoff_still_send(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_xon_xoff_still_send(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn sw_flow_con_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_sw_flow_con_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn xonoff_del(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_xonoff_del(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn force_xon(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_force_xon(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn force_xoff(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_force_xoff(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn send_xon(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_send_xon(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn send_xoff(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_send_xoff(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SwfcConf1(pub u32);

impl SwfcConf1 {
    pub const fn xon_threshold(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_xon_threshold(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn xoff_threshold(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_xoff_threshold(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxbrkConfSync(pub u32);

impl TxbrkConfSync {
    pub const fn tx_brk_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_tx_brk_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IdleConfSync(pub u32);

impl IdleConfSync {
    pub const fn rx_idle_thrhd(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_rx_idle_thrhd(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
    pub const fn tx_idle_num(self) -> u32 { get(self.0, 10, 10) }
    pub const fn set_tx_idle_num(&mut self, value: u32) { set(&mut self.0, 10, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Rs485ConfSync(pub u32);

impl Rs485ConfSync {
    pub const fn rs485_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rs485_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn dl0_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_dl0_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn dl1_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_dl1_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn rs485tx_rx_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_rs485tx_rx_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn rs485rxby_tx_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_rs485rxby_tx_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn rs485_rx_dly_num(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_rs485_rx_dly_num(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn rs485_tx_dly_num(self) -> u32 { get(self.0, 6, 4) }
    pub const fn set_rs485_tx_dly_num(&mut self, value: u32) { set(&mut self.0, 6, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AtCmdPrecntSync(pub u32);

impl AtCmdPrecntSync {
    pub const fn pre_idle_num(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_pre_idle_num(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AtCmdPostcntSync(pub u32);

impl AtCmdPostcntSync {
    pub const fn post_idle_num(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_post_idle_num(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AtCmdGaptoutSync(pub u32);

impl AtCmdGaptoutSync {
    pub const fn rx_gap_tout(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_rx_gap_tout(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AtCmdCharSync(pub u32);

impl AtCmdCharSync {
    pub const fn at_cmd_char(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_at_cmd_char(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn char_num(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_char_num(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MemConf(pub u32);

impl MemConf {
    pub const fn mem_force_pd(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn mem_force_pu(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ToutConfSync(pub u32);

impl ToutConfSync {
    pub const fn rx_tout_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rx_tout_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rx_tout_flow_dis(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rx_tout_flow_dis(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rx_tout_thrhd(self) -> u32 { get(self.0, 2, 10) }
    pub const fn set_rx_tout_thrhd(&mut self, value: u32) { set(&mut self.0, 2, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MemTxStatus(pub u32);

impl MemTxStatus {
    pub const fn tx_sram_waddr(self) -> u32 { get(self.0, 0, 8) }
    pub const fn tx_sram_raddr(self) -> u32 { get(self.0, 9, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MemRxStatus(pub u32);

impl MemRxStatus {
    pub const fn rx_sram_raddr(self) -> u32 { get(self.0, 0, 8) }
    pub const fn rx_sram_waddr(self) -> u32 { get(self.0, 9, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FsmStatus(pub u32);

impl FsmStatus {
    pub const fn st_urx_out(self) -> u32 { get(self.0, 0, 4) }
    pub const fn st_utx_out(self) -> u32 { get(self.0, 4, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pospulse(pub u32);

impl Pospulse {
    pub const fn posedge_min_cnt(self) -> u32 { get(self.0, 0, 12) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Negpulse(pub u32);

impl Negpulse {
    pub const fn negedge_min_cnt(self) -> u32 { get(self.0, 0, 12) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Lowpulse(pub u32);

impl Lowpulse {
    pub const fn lowpulse_min_cnt(self) -> u32 { get(self.0, 0, 12) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Highpulse(pub u32);

impl Highpulse {
    pub const fn highpulse_min_cnt(self) -> u32 { get(self.0, 0, 12) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxdCnt(pub u32);

impl RxdCnt {
    pub const fn rxd_edge_cnt(self) -> u32 { get(self.0, 0, 10) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkConf(pub u32);

impl ClkConf {
    pub const fn tx_sclk_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_tx_sclk_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn rx_sclk_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_rx_sclk_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn tx_rst_core(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_tx_rst_core(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn rx_rst_core(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_rx_rst_core(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AfifoStatus(pub u32);

impl AfifoStatus {
    pub const fn tx_afifo_full(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn tx_afifo_empty(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn rx_afifo_full(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn rx_afifo_empty(self) -> bool { get(self.0, 3, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegUpdate(pub u32);

impl RegUpdate {
    pub const fn reg_update(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_update(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Id(pub u32);

impl Id {
    pub const fn id(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_id(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

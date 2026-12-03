/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/uhci_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Uhci {
    address: usize,
}

impl Uhci {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn conf0(self) -> Reg<Conf0, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn conf1(self) -> Reg<Conf1, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn state0(self) -> Reg<State0, R> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn state1(self) -> Reg<State1, R> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn escape_conf(self) -> Reg<EscapeConf, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn hung_conf(self) -> Reg<HungConf, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn ack_num(self) -> Reg<AckNum, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn rx_head(self) -> Reg<RxHead, R> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn quick_sent(self) -> Reg<QuickSent, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn reg_q0_word(self, n: usize) -> Reg<RegQ0Word, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x34 + n * 0x4) } }
    pub const fn reg_q1_word(self, n: usize) -> Reg<RegQ1Word, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x3c + n * 0x4) } }
    pub const fn reg_q2_word(self, n: usize) -> Reg<RegQ2Word, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x44 + n * 0x4) } }
    pub const fn reg_q3_word(self, n: usize) -> Reg<RegQ3Word, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x4c + n * 0x4) } }
    pub const fn reg_q4_word(self, n: usize) -> Reg<RegQ4Word, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x54 + n * 0x4) } }
    pub const fn reg_q5_word(self, n: usize) -> Reg<RegQ5Word, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x5c + n * 0x4) } }
    pub const fn reg_q6_word(self, n: usize) -> Reg<RegQ6Word, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x64 + n * 0x4) } }
    pub const fn esc_conf0(self) -> Reg<EscConf0, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn esc_conf1(self) -> Reg<EscConf1, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn esc_conf2(self) -> Reg<EscConf2, RW> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn esc_conf3(self) -> Reg<EscConf3, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn pkt_thres(self) -> Reg<PktThres, RW> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x80) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Conf0(pub u32);

impl Conf0 {
    pub const fn tx_rst(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tx_rst(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rx_rst(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rx_rst(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn uart0_ce(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_uart0_ce(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn uart1_ce(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_uart1_ce(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn seper_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_seper_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn head_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_head_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn crc_rec_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_crc_rec_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn uart_idle_eof_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_uart_idle_eof_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn len_eof_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_len_eof_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn encode_crc_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_encode_crc_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn clk_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn uart_rx_brk_eof_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_uart_rx_brk_eof_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn rx_start_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rx_start_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tx_start_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tx_start_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rx_hung_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rx_hung_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn tx_hung_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tx_hung_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn send_s_reg_q_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_send_s_reg_q_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn send_a_reg_q_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_send_a_reg_q_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn out_eof_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_out_eof_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn app_ctrl0_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_app_ctrl0_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn app_ctrl1_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_app_ctrl1_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn rx_start_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn tx_start_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn rx_hung_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn tx_hung_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn send_s_reg_q_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn send_a_reg_q_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn outlink_eof_err_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn app_ctrl0_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn app_ctrl1_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn rx_start_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rx_start_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tx_start_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tx_start_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rx_hung_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rx_hung_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn tx_hung_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tx_hung_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn send_s_reg_q_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_send_s_reg_q_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn send_a_reg_q_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_send_a_reg_q_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn outlink_eof_err_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_outlink_eof_err_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn app_ctrl0_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_app_ctrl0_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn app_ctrl1_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_app_ctrl1_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_rx_start_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_tx_start_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_rx_hung_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_tx_hung_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_send_s_reg_q_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_send_a_reg_q_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_outlink_eof_err_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_app_ctrl0_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_app_ctrl1_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Conf1(pub u32);

impl Conf1 {
    pub const fn check_sum_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_check_sum_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn check_seq_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_check_seq_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn crc_disable(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_crc_disable(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn save_head(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_save_head(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn tx_check_sum_re(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_tx_check_sum_re(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn tx_ack_num_re(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_tx_ack_num_re(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn wait_sw_start(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_wait_sw_start(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_sw_start(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct State0(pub u32);

impl State0 {
    pub const fn rx_err_cause(self) -> u32 { get(self.0, 0, 3) }
    pub const fn decode_state(self) -> u32 { get(self.0, 3, 3) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct State1(pub u32);

impl State1 {
    pub const fn encode_state(self) -> u32 { get(self.0, 0, 3) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EscapeConf(pub u32);

impl EscapeConf {
    pub const fn tx_c0_esc_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tx_c0_esc_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tx_db_esc_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tx_db_esc_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn tx_11_esc_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_tx_11_esc_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn tx_13_esc_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tx_13_esc_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn rx_c0_esc_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_rx_c0_esc_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn rx_db_esc_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_rx_db_esc_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn rx_11_esc_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_rx_11_esc_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn rx_13_esc_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_rx_13_esc_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HungConf(pub u32);

impl HungConf {
    pub const fn txfifo_timeout(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_txfifo_timeout(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn txfifo_timeout_shift(self) -> u32 { get(self.0, 8, 3) }
    pub const fn set_txfifo_timeout_shift(&mut self, value: u32) { set(&mut self.0, 8, 3, value) }
    pub const fn txfifo_timeout_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_txfifo_timeout_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn rxfifo_timeout(self) -> u32 { get(self.0, 12, 8) }
    pub const fn set_rxfifo_timeout(&mut self, value: u32) { set(&mut self.0, 12, 8, value) }
    pub const fn rxfifo_timeout_shift(self) -> u32 { get(self.0, 20, 3) }
    pub const fn set_rxfifo_timeout_shift(&mut self, value: u32) { set(&mut self.0, 20, 3, value) }
    pub const fn rxfifo_timeout_ena(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_rxfifo_timeout_ena(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AckNum(pub u32);

impl AckNum {
    pub const fn ack_num(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_ack_num(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn set_ack_num_load(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxHead(pub u32);

impl RxHead {
    pub const fn rx_head(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct QuickSent(pub u32);

impl QuickSent {
    pub const fn single_send_num(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_single_send_num(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn set_single_send_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn always_send_num(self) -> u32 { get(self.0, 4, 3) }
    pub const fn set_always_send_num(&mut self, value: u32) { set(&mut self.0, 4, 3, value) }
    pub const fn always_send_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_always_send_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegQ0Word(pub u32);

impl RegQ0Word {
    pub const fn send_q0_word(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_send_q0_word(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegQ1Word(pub u32);

impl RegQ1Word {
    pub const fn send_q1_word(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_send_q1_word(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegQ2Word(pub u32);

impl RegQ2Word {
    pub const fn send_q2_word(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_send_q2_word(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegQ3Word(pub u32);

impl RegQ3Word {
    pub const fn send_q3_word(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_send_q3_word(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegQ4Word(pub u32);

impl RegQ4Word {
    pub const fn send_q4_word(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_send_q4_word(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegQ5Word(pub u32);

impl RegQ5Word {
    pub const fn send_q5_word(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_send_q5_word(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegQ6Word(pub u32);

impl RegQ6Word {
    pub const fn send_q6_word(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_send_q6_word(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EscConf0(pub u32);

impl EscConf0 {
    pub const fn seper_char(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_seper_char(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn seper_esc_char0(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_seper_esc_char0(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn seper_esc_char1(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_seper_esc_char1(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EscConf1(pub u32);

impl EscConf1 {
    pub const fn esc_seq0(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_esc_seq0(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn esc_seq0_char0(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_esc_seq0_char0(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn esc_seq0_char1(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_esc_seq0_char1(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EscConf2(pub u32);

impl EscConf2 {
    pub const fn esc_seq1(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_esc_seq1(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn esc_seq1_char0(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_esc_seq1_char0(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn esc_seq1_char1(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_esc_seq1_char1(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EscConf3(pub u32);

impl EscConf3 {
    pub const fn esc_seq2(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_esc_seq2(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn esc_seq2_char0(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_esc_seq2_char0(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn esc_seq2_char1(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_esc_seq2_char1(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PktThres(pub u32);

impl PktThres {
    pub const fn pkt_thrs(self) -> u32 { get(self.0, 0, 13) }
    pub const fn set_pkt_thrs(&mut self, value: u32) { set(&mut self.0, 0, 13, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

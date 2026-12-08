/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/spi_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Spi {
    address: usize,
}

impl Spi {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn cmd(self) -> Reg<Cmd, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn addr(self) -> Reg<Addr, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn ctrl(self) -> Reg<Ctrl, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn clock(self) -> Reg<Clock, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn user(self) -> Reg<User, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn user1(self) -> Reg<User1, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn user2(self) -> Reg<User2, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn ms_dlen(self) -> Reg<MsDlen, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn misc(self) -> Reg<Misc, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn din_mode(self) -> Reg<DinMode, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn din_num(self) -> Reg<DinNum, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn dout_mode(self) -> Reg<DoutMode, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn dma_conf(self) -> Reg<DmaConf, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn dma_int_ena(self) -> Reg<DmaIntEna, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn dma_int_clr(self) -> Reg<DmaIntClr, W> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn dma_int_raw(self) -> Reg<DmaIntRaw, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn dma_int_st(self) -> Reg<DmaIntSt, R> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn dma_int_set(self) -> Reg<DmaIntSet, W> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn w(self, n: usize) -> Reg<WReg, RW> { assert!(n < 16); unsafe { Reg::new(self.address + 0x98 + n * 0x4) } }
    pub const fn slave(self) -> Reg<Slave, RW> { unsafe { Reg::new(self.address + 0xe0) } }
    pub const fn slave1(self) -> Reg<Slave1, RW> { unsafe { Reg::new(self.address + 0xe4) } }
    pub const fn clk_gate(self) -> Reg<ClkGate, RW> { unsafe { Reg::new(self.address + 0xe8) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0xf0) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cmd(pub u32);

impl Cmd {
    pub const fn conf_bitlen(self) -> u32 { get(self.0, 0, 18) }
    pub const fn set_conf_bitlen(&mut self, value: u32) { set(&mut self.0, 0, 18, value) }
    pub const fn set_update(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn usr(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_usr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Addr(pub u32);

impl Addr {
    pub const fn usr_addr_value(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_usr_addr_value(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctrl(pub u32);

impl Ctrl {
    pub const fn dummy_out(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_dummy_out(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn faddr_dual(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_faddr_dual(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn faddr_quad(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_faddr_quad(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn faddr_oct(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_faddr_oct(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn fcmd_dual(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_fcmd_dual(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn fcmd_quad(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_fcmd_quad(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn fcmd_oct(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_fcmd_oct(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn fread_dual(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_fread_dual(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn fread_quad(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_fread_quad(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn fread_oct(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_fread_oct(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn q_pol(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_q_pol(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn d_pol(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_d_pol(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn hold_pol(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_hold_pol(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn wp_pol(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_wp_pol(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn rd_bit_order(self) -> u32 { get(self.0, 23, 2) }
    pub const fn set_rd_bit_order(&mut self, value: u32) { set(&mut self.0, 23, 2, value) }
    pub const fn wr_bit_order(self) -> u32 { get(self.0, 25, 2) }
    pub const fn set_wr_bit_order(&mut self, value: u32) { set(&mut self.0, 25, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Clock(pub u32);

impl Clock {
    pub const fn clkcnt_l(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_clkcnt_l(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn clkcnt_h(self) -> u32 { get(self.0, 6, 6) }
    pub const fn set_clkcnt_h(&mut self, value: u32) { set(&mut self.0, 6, 6, value) }
    pub const fn clkcnt_n(self) -> u32 { get(self.0, 12, 6) }
    pub const fn set_clkcnt_n(&mut self, value: u32) { set(&mut self.0, 12, 6, value) }
    pub const fn clkdiv_pre(self) -> u32 { get(self.0, 18, 4) }
    pub const fn set_clkdiv_pre(&mut self, value: u32) { set(&mut self.0, 18, 4, value) }
    pub const fn clk_equ_sysclk(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_equ_sysclk(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct User(pub u32);

impl User {
    pub const fn doutdin(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_doutdin(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn qpi_mode(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_qpi_mode(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn opi_mode(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_opi_mode(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn tsck_i_edge(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_tsck_i_edge(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn cs_hold(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_cs_hold(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn cs_setup(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_cs_setup(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn rsck_i_edge(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_rsck_i_edge(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ck_out_edge(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ck_out_edge(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn fwrite_dual(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_fwrite_dual(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn fwrite_quad(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_fwrite_quad(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn fwrite_oct(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_fwrite_oct(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn usr_conf_nxt(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_usr_conf_nxt(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn sio(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_sio(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn usr_miso_highpart(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_usr_miso_highpart(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn usr_mosi_highpart(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_usr_mosi_highpart(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn usr_dummy_idle(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_usr_dummy_idle(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn usr_mosi(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_usr_mosi(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn usr_miso(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_usr_miso(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn usr_dummy(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_usr_dummy(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn usr_addr(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_usr_addr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn usr_command(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_usr_command(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct User1(pub u32);

impl User1 {
    pub const fn usr_dummy_cyclelen(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_usr_dummy_cyclelen(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn mst_wfull_err_end_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_mst_wfull_err_end_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn cs_setup_time(self) -> u32 { get(self.0, 17, 5) }
    pub const fn set_cs_setup_time(&mut self, value: u32) { set(&mut self.0, 17, 5, value) }
    pub const fn cs_hold_time(self) -> u32 { get(self.0, 22, 5) }
    pub const fn set_cs_hold_time(&mut self, value: u32) { set(&mut self.0, 22, 5, value) }
    pub const fn usr_addr_bitlen(self) -> u32 { get(self.0, 27, 5) }
    pub const fn set_usr_addr_bitlen(&mut self, value: u32) { set(&mut self.0, 27, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct User2(pub u32);

impl User2 {
    pub const fn usr_command_value(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_usr_command_value(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn mst_rempty_err_end_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_mst_rempty_err_end_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn usr_command_bitlen(self) -> u32 { get(self.0, 28, 4) }
    pub const fn set_usr_command_bitlen(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MsDlen(pub u32);

impl MsDlen {
    pub const fn ms_data_bitlen(self) -> u32 { get(self.0, 0, 18) }
    pub const fn set_ms_data_bitlen(&mut self, value: u32) { set(&mut self.0, 0, 18, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Misc(pub u32);

impl Misc {
    pub const fn cs0_dis(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cs0_dis(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn cs1_dis(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_cs1_dis(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn cs2_dis(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_cs2_dis(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn cs3_dis(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_cs3_dis(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn cs4_dis(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_cs4_dis(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn cs5_dis(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_cs5_dis(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ck_dis(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ck_dis(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn master_cs_pol(self) -> u32 { get(self.0, 7, 6) }
    pub const fn set_master_cs_pol(&mut self, value: u32) { set(&mut self.0, 7, 6, value) }
    pub const fn clk_data_dtr_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_clk_data_dtr_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn data_dtr_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_data_dtr_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn addr_dtr_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_addr_dtr_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn cmd_dtr_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_cmd_dtr_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn slave_cs_pol(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_slave_cs_pol(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn dqs_idle_edge(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_dqs_idle_edge(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn ck_idle_edge(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_ck_idle_edge(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn cs_keep_active(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_cs_keep_active(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn quad_din_pin_swap(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_quad_din_pin_swap(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DinMode(pub u32);

impl DinMode {
    pub const fn din0_mode(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_din0_mode(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn din1_mode(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_din1_mode(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn din2_mode(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_din2_mode(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn din3_mode(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_din3_mode(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn din4_mode(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_din4_mode(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn din5_mode(self) -> u32 { get(self.0, 10, 2) }
    pub const fn set_din5_mode(&mut self, value: u32) { set(&mut self.0, 10, 2, value) }
    pub const fn din6_mode(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_din6_mode(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn din7_mode(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_din7_mode(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn timing_hclk_active(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_timing_hclk_active(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DinNum(pub u32);

impl DinNum {
    pub const fn din0_num(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_din0_num(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn din1_num(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_din1_num(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn din2_num(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_din2_num(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn din3_num(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_din3_num(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn din4_num(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_din4_num(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn din5_num(self) -> u32 { get(self.0, 10, 2) }
    pub const fn set_din5_num(&mut self, value: u32) { set(&mut self.0, 10, 2, value) }
    pub const fn din6_num(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_din6_num(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn din7_num(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_din7_num(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DoutMode(pub u32);

impl DoutMode {
    pub const fn dout0_mode(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dout0_mode(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn dout1_mode(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_dout1_mode(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn dout2_mode(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_dout2_mode(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn dout3_mode(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_dout3_mode(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn dout4_mode(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_dout4_mode(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn dout5_mode(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_dout5_mode(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dout6_mode(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dout6_mode(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dout7_mode(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dout7_mode(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn d_dqs_mode(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_d_dqs_mode(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaConf(pub u32);

impl DmaConf {
    pub const fn dma_outfifo_empty(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn dma_infifo_full(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn dma_slv_seg_trans_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_dma_slv_seg_trans_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn slv_rx_seg_trans_clr_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_slv_rx_seg_trans_clr_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn slv_tx_seg_trans_clr_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_slv_tx_seg_trans_clr_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn rx_eof_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_rx_eof_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn dma_rx_ena(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_dma_rx_ena(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn dma_tx_ena(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_dma_tx_ena(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_rx_afifo_rst(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_buf_afifo_rst(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_dma_afifo_rst(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaIntEna(pub u32);

impl DmaIntEna {
    pub const fn dma_infifo_full_err_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dma_infifo_full_err_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn dma_outfifo_empty_err_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_dma_outfifo_empty_err_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn slv_ex_qpi_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_slv_ex_qpi_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn slv_en_qpi_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slv_en_qpi_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn slv_cmd7_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_slv_cmd7_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn slv_cmd8_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_slv_cmd8_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn slv_cmd9_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_slv_cmd9_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn slv_cmda_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_slv_cmda_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn slv_rd_dma_done_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_slv_rd_dma_done_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn slv_wr_dma_done_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_slv_wr_dma_done_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn slv_rd_buf_done_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_slv_rd_buf_done_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn slv_wr_buf_done_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_slv_wr_buf_done_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn trans_done_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_trans_done_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn dma_seg_trans_done_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_dma_seg_trans_done_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn seg_magic_err_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_seg_magic_err_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn slv_buf_addr_err_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_slv_buf_addr_err_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn slv_cmd_err_int_ena(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slv_cmd_err_int_ena(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn mst_rx_afifo_wfull_err_int_ena(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_mst_rx_afifo_wfull_err_int_ena(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn mst_tx_afifo_rempty_err_int_ena(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_mst_tx_afifo_rempty_err_int_ena(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn app2_int_ena(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_app2_int_ena(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn app1_int_ena(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_app1_int_ena(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaIntClr(pub u32);

impl DmaIntClr {
    pub const fn set_dma_infifo_full_err_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_dma_outfifo_empty_err_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_slv_ex_qpi_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_slv_en_qpi_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_slv_cmd7_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_slv_cmd8_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_slv_cmd9_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_slv_cmda_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_slv_rd_dma_done_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_slv_wr_dma_done_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_slv_rd_buf_done_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_slv_wr_buf_done_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_trans_done_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_dma_seg_trans_done_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_seg_magic_err_int_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_slv_buf_addr_err_int_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_slv_cmd_err_int_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_mst_rx_afifo_wfull_err_int_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_mst_tx_afifo_rempty_err_int_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_app2_int_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_app1_int_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaIntRaw(pub u32);

impl DmaIntRaw {
    pub const fn dma_infifo_full_err_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dma_infifo_full_err_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn dma_outfifo_empty_err_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_dma_outfifo_empty_err_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn slv_ex_qpi_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_slv_ex_qpi_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn slv_en_qpi_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slv_en_qpi_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn slv_cmd7_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_slv_cmd7_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn slv_cmd8_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_slv_cmd8_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn slv_cmd9_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_slv_cmd9_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn slv_cmda_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_slv_cmda_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn slv_rd_dma_done_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_slv_rd_dma_done_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn slv_wr_dma_done_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_slv_wr_dma_done_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn slv_rd_buf_done_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_slv_rd_buf_done_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn slv_wr_buf_done_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_slv_wr_buf_done_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn trans_done_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_trans_done_int_raw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn dma_seg_trans_done_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_dma_seg_trans_done_int_raw(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn seg_magic_err_int_raw(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_seg_magic_err_int_raw(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn slv_buf_addr_err_int_raw(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_slv_buf_addr_err_int_raw(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn slv_cmd_err_int_raw(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slv_cmd_err_int_raw(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn mst_rx_afifo_wfull_err_int_raw(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_mst_rx_afifo_wfull_err_int_raw(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn mst_tx_afifo_rempty_err_int_raw(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_mst_tx_afifo_rempty_err_int_raw(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn app2_int_raw(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_app2_int_raw(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn app1_int_raw(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_app1_int_raw(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaIntSt(pub u32);

impl DmaIntSt {
    pub const fn dma_infifo_full_err_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn dma_outfifo_empty_err_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn slv_ex_qpi_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn slv_en_qpi_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn slv_cmd7_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn slv_cmd8_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn slv_cmd9_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn slv_cmda_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn slv_rd_dma_done_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn slv_wr_dma_done_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn slv_rd_buf_done_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn slv_wr_buf_done_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn trans_done_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn dma_seg_trans_done_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn seg_magic_err_int_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn slv_buf_addr_err_int_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn slv_cmd_err_int_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn mst_rx_afifo_wfull_err_int_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn mst_tx_afifo_rempty_err_int_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn app2_int_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn app1_int_st(self) -> bool { get(self.0, 20, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaIntSet(pub u32);

impl DmaIntSet {
    pub const fn set_dma_infifo_full_err_int_set(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_dma_outfifo_empty_err_int_set(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_slv_ex_qpi_int_set(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_slv_en_qpi_int_set(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_slv_cmd7_int_set(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_slv_cmd8_int_set(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_slv_cmd9_int_set(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_slv_cmda_int_set(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_slv_rd_dma_done_int_set(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_slv_wr_dma_done_int_set(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_slv_rd_buf_done_int_set(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_slv_wr_buf_done_int_set(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_trans_done_int_set(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_dma_seg_trans_done_int_set(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_seg_magic_err_int_set(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_slv_buf_addr_err_int_set(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_slv_cmd_err_int_set(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_mst_rx_afifo_wfull_err_int_set(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_mst_tx_afifo_rempty_err_int_set(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_app2_int_set(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_app1_int_set(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WReg(pub u32);

impl WReg {
    pub const fn buf(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_buf(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slave(pub u32);

impl Slave {
    pub const fn clk_mode(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_clk_mode(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn clk_mode_13(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_clk_mode_13(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn rsck_data_out(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_rsck_data_out(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn slv_rddma_bitlen_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_slv_rddma_bitlen_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn slv_wrdma_bitlen_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_slv_wrdma_bitlen_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn slv_rdbuf_bitlen_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_slv_rdbuf_bitlen_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn slv_wrbuf_bitlen_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_slv_wrbuf_bitlen_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn slv_last_byte_strb(self) -> u32 { get(self.0, 12, 8) }
    pub const fn dma_seg_magic_value(self) -> u32 { get(self.0, 22, 4) }
    pub const fn set_dma_seg_magic_value(&mut self, value: u32) { set(&mut self.0, 22, 4, value) }
    pub const fn slave_mode(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_slave_mode(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_soft_reset(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn usr_conf(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_usr_conf(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn mst_fd_wait_dma_tx_data(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_mst_fd_wait_dma_tx_data(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slave1(pub u32);

impl Slave1 {
    pub const fn slv_data_bitlen(self) -> u32 { get(self.0, 0, 18) }
    pub const fn set_slv_data_bitlen(&mut self, value: u32) { set(&mut self.0, 0, 18, value) }
    pub const fn slv_last_command(self) -> u32 { get(self.0, 18, 8) }
    pub const fn set_slv_last_command(&mut self, value: u32) { set(&mut self.0, 18, 8, value) }
    pub const fn slv_last_addr(self) -> u32 { get(self.0, 26, 6) }
    pub const fn set_slv_last_addr(&mut self, value: u32) { set(&mut self.0, 26, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkGate(pub u32);

impl ClkGate {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mst_clk_active(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mst_clk_active(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mst_clk_sel(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mst_clk_sel(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

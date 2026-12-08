/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/lp_spi_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct LpSpi {
    address: usize,
}

impl LpSpi {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn spi_cmd(self) -> Reg<SpiCmd, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn spi_addr(self) -> Reg<SpiAddr, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn spi_ctrl(self) -> Reg<SpiCtrl, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn spi_clock(self) -> Reg<SpiClock, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn spi_user(self) -> Reg<SpiUser, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn spi_user1(self) -> Reg<SpiUser1, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn spi_user2(self) -> Reg<SpiUser2, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn spi_ms_dlen(self) -> Reg<SpiMsDlen, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn spi_misc(self) -> Reg<SpiMisc, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn spi_din_mode(self) -> Reg<SpiDinMode, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn spi_din_num(self) -> Reg<SpiDinNum, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn spi_dout_mode(self) -> Reg<SpiDoutMode, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn spi_dma_conf(self) -> Reg<SpiDmaConf, W> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn spi_dma_int_ena(self) -> Reg<SpiDmaIntEna, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn spi_dma_int_clr(self) -> Reg<SpiDmaIntClr, W> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn spi_dma_int_raw(self) -> Reg<SpiDmaIntRaw, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn spi_dma_int_st(self) -> Reg<SpiDmaIntSt, R> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn spi_sleep_conf0(self) -> Reg<SpiSleepConf0, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn spi_sleep_conf1(self) -> Reg<SpiSleepConf1, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn spi_dma_int_set(self) -> Reg<SpiDmaIntSet, W> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn spi_w(self, n: usize) -> Reg<SpiW, RW> { assert!(n < 16); unsafe { Reg::new(self.address + 0x98 + n * 0x4) } }
    pub const fn spi_slave(self) -> Reg<SpiSlave, RW> { unsafe { Reg::new(self.address + 0xe0) } }
    pub const fn spi_slave1(self) -> Reg<SpiSlave1, RW> { unsafe { Reg::new(self.address + 0xe4) } }
    pub const fn spi_clk_gate(self) -> Reg<SpiClkGate, RW> { unsafe { Reg::new(self.address + 0xe8) } }
    pub const fn spi_date(self) -> Reg<SpiDate, RW> { unsafe { Reg::new(self.address + 0xf0) } }
    pub const fn rnd_eco_cs(self) -> Reg<RndEcoCs, RW> { unsafe { Reg::new(self.address + 0xf4) } }
    pub const fn rnd_eco_low(self) -> Reg<RndEcoLow, RW> { unsafe { Reg::new(self.address + 0xf8) } }
    pub const fn rnd_eco_high(self) -> Reg<RndEcoHigh, RW> { unsafe { Reg::new(self.address + 0xfc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiCmd(pub u32);

impl SpiCmd {
    pub const fn set_reg_update(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn reg_usr(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_reg_usr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiAddr(pub u32);

impl SpiAddr {
    pub const fn reg_usr_addr_value(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_reg_usr_addr_value(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiCtrl(pub u32);

impl SpiCtrl {
    pub const fn reg_dummy_out(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_dummy_out(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_q_pol(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_reg_q_pol(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn reg_d_pol(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_reg_d_pol(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn reg_rd_bit_order(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_reg_rd_bit_order(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn reg_wr_bit_order(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_reg_wr_bit_order(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiClock(pub u32);

impl SpiClock {
    pub const fn reg_clkcnt_l(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_reg_clkcnt_l(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn reg_clkcnt_h(self) -> u32 { get(self.0, 6, 6) }
    pub const fn set_reg_clkcnt_h(&mut self, value: u32) { set(&mut self.0, 6, 6, value) }
    pub const fn reg_clkcnt_n(self) -> u32 { get(self.0, 12, 6) }
    pub const fn set_reg_clkcnt_n(&mut self, value: u32) { set(&mut self.0, 12, 6, value) }
    pub const fn reg_clkdiv_pre(self) -> u32 { get(self.0, 18, 4) }
    pub const fn set_reg_clkdiv_pre(&mut self, value: u32) { set(&mut self.0, 18, 4, value) }
    pub const fn reg_clk_equ_sysclk(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_reg_clk_equ_sysclk(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiUser(pub u32);

impl SpiUser {
    pub const fn reg_doutdin(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_doutdin(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_tsck_i_edge(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_reg_tsck_i_edge(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn reg_cs_hold(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_reg_cs_hold(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn reg_cs_setup(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_reg_cs_setup(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn reg_rsck_i_edge(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_rsck_i_edge(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_ck_out_edge(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_ck_out_edge(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_sio(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_reg_sio(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn reg_usr_miso_highpart(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_reg_usr_miso_highpart(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn reg_usr_mosi_highpart(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_reg_usr_mosi_highpart(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn reg_usr_dummy_idle(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_reg_usr_dummy_idle(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn reg_usr_mosi(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_reg_usr_mosi(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn reg_usr_miso(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_reg_usr_miso(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn reg_usr_dummy(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_reg_usr_dummy(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn reg_usr_addr(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_reg_usr_addr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn reg_usr_command(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_reg_usr_command(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiUser1(pub u32);

impl SpiUser1 {
    pub const fn reg_usr_dummy_cyclelen(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_usr_dummy_cyclelen(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_mst_wfull_err_end_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_reg_mst_wfull_err_end_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn reg_cs_setup_time(self) -> u32 { get(self.0, 17, 5) }
    pub const fn set_reg_cs_setup_time(&mut self, value: u32) { set(&mut self.0, 17, 5, value) }
    pub const fn reg_cs_hold_time(self) -> u32 { get(self.0, 22, 5) }
    pub const fn set_reg_cs_hold_time(&mut self, value: u32) { set(&mut self.0, 22, 5, value) }
    pub const fn reg_usr_addr_bitlen(self) -> u32 { get(self.0, 27, 5) }
    pub const fn set_reg_usr_addr_bitlen(&mut self, value: u32) { set(&mut self.0, 27, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiUser2(pub u32);

impl SpiUser2 {
    pub const fn reg_usr_command_value(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_reg_usr_command_value(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn reg_mst_rempty_err_end_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_reg_mst_rempty_err_end_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn reg_usr_command_bitlen(self) -> u32 { get(self.0, 28, 4) }
    pub const fn set_reg_usr_command_bitlen(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiMsDlen(pub u32);

impl SpiMsDlen {
    pub const fn reg_ms_data_bitlen(self) -> u32 { get(self.0, 0, 18) }
    pub const fn set_reg_ms_data_bitlen(&mut self, value: u32) { set(&mut self.0, 0, 18, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiMisc(pub u32);

impl SpiMisc {
    pub const fn reg_cs0_dis(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_cs0_dis(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_ck_dis(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_reg_ck_dis(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn reg_master_cs_pol(self) -> u32 { get(self.0, 7, 3) }
    pub const fn set_reg_master_cs_pol(&mut self, value: u32) { set(&mut self.0, 7, 3, value) }
    pub const fn reg_slave_cs_pol(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_reg_slave_cs_pol(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn reg_ck_idle_edge(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_reg_ck_idle_edge(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn reg_cs_keep_active(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_reg_cs_keep_active(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiDinMode(pub u32);

impl SpiDinMode {
    pub const fn reg_din0_mode(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_reg_din0_mode(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn reg_din1_mode(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_reg_din1_mode(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn reg_din2_mode(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_reg_din2_mode(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn reg_din3_mode(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_reg_din3_mode(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn reg_timing_hclk_active(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_reg_timing_hclk_active(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiDinNum(pub u32);

impl SpiDinNum {
    pub const fn reg_din0_num(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_reg_din0_num(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn reg_din1_num(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_reg_din1_num(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn reg_din2_num(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_reg_din2_num(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn reg_din3_num(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_reg_din3_num(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiDoutMode(pub u32);

impl SpiDoutMode {
    pub const fn reg_dout0_mode(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_dout0_mode(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_dout1_mode(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_dout1_mode(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_dout2_mode(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_dout2_mode(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_dout3_mode(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_dout3_mode(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiDmaConf(pub u32);

impl SpiDmaConf {
    pub const fn set_reg_rx_afifo_rst(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_reg_buf_afifo_rst(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiDmaIntEna(pub u32);

impl SpiDmaIntEna {
    pub const fn reg_slv_rd_buf_done_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_slv_rd_buf_done_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_slv_wr_buf_done_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_slv_wr_buf_done_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_trans_done_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_reg_trans_done_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn reg_spi_wakeup_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_reg_spi_wakeup_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn reg_slv_buf_addr_err_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_reg_slv_buf_addr_err_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn reg_slv_cmd_err_int_ena(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_reg_slv_cmd_err_int_ena(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn reg_mst_rx_afifo_wfull_err_int_ena(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_reg_mst_rx_afifo_wfull_err_int_ena(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn reg_mst_tx_afifo_rempty_err_int_ena(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_reg_mst_tx_afifo_rempty_err_int_ena(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn reg_app2_int_ena(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_reg_app2_int_ena(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn reg_app1_int_ena(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_reg_app1_int_ena(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiDmaIntClr(pub u32);

impl SpiDmaIntClr {
    pub const fn set_reg_slv_rd_buf_done_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_reg_slv_wr_buf_done_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_reg_trans_done_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_reg_spi_wakeup_int_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_reg_slv_buf_addr_err_int_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_reg_slv_cmd_err_int_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_reg_mst_rx_afifo_wfull_err_int_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_reg_mst_tx_afifo_rempty_err_int_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_reg_app2_int_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_reg_app1_int_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiDmaIntRaw(pub u32);

impl SpiDmaIntRaw {
    pub const fn reg_slv_rd_buf_done_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_slv_rd_buf_done_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_slv_wr_buf_done_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_slv_wr_buf_done_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_trans_done_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_reg_trans_done_int_raw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn reg_spi_wakeup_int_raw(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_reg_spi_wakeup_int_raw(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn reg_slv_buf_addr_err_int_raw(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_reg_slv_buf_addr_err_int_raw(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn reg_slv_cmd_err_int_raw(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_reg_slv_cmd_err_int_raw(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn reg_mst_rx_afifo_wfull_err_int_raw(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_reg_mst_rx_afifo_wfull_err_int_raw(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn reg_mst_tx_afifo_rempty_err_int_raw(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_reg_mst_tx_afifo_rempty_err_int_raw(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn reg_app2_int_raw(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_reg_app2_int_raw(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn reg_app1_int_raw(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_reg_app1_int_raw(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiDmaIntSt(pub u32);

impl SpiDmaIntSt {
    pub const fn reg_slv_rd_buf_done_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn reg_slv_wr_buf_done_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn reg_trans_done_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn reg_spi_wakeup_int_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn reg_slv_buf_addr_err_int_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn reg_slv_cmd_err_int_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn reg_mst_rx_afifo_wfull_err_int_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn reg_mst_tx_afifo_rempty_err_int_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn reg_app2_int_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn reg_app1_int_st(self) -> bool { get(self.0, 20, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiSleepConf0(pub u32);

impl SpiSleepConf0 {
    pub const fn reg_slv_wk_char0(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_slv_wk_char0(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_slv_wk_char_num(self) -> u32 { get(self.0, 8, 3) }
    pub const fn set_reg_slv_wk_char_num(&mut self, value: u32) { set(&mut self.0, 8, 3, value) }
    pub const fn reg_slv_wk_char_mask(self) -> u32 { get(self.0, 11, 5) }
    pub const fn set_reg_slv_wk_char_mask(&mut self, value: u32) { set(&mut self.0, 11, 5, value) }
    pub const fn reg_slv_wk_mode_sel(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_reg_slv_wk_mode_sel(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn reg_sleep_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_reg_sleep_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn reg_sleep_dis_rxfifo_wr_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_reg_sleep_dis_rxfifo_wr_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn reg_sleep_wk_data_sel(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_reg_sleep_wk_data_sel(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiSleepConf1(pub u32);

impl SpiSleepConf1 {
    pub const fn reg_slv_wk_char1(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_slv_wk_char1(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_slv_wk_char2(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_reg_slv_wk_char2(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn reg_slv_wk_char3(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_slv_wk_char3(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn reg_slv_wk_char4(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_reg_slv_wk_char4(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiDmaIntSet(pub u32);

impl SpiDmaIntSet {
    pub const fn set_spi_slv_rd_buf_done_int_set(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_spi_slv_wr_buf_done_int_set(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_spi_trans_done_int_set(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_spi_slv_buf_addr_err_int_set(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_spi_slv_cmd_err_int_set(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_spi_mst_rx_afifo_wfull_err_int_set(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_spi_mst_tx_afifo_rempty_err_int_set(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_spi_app2_int_set(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_spi_app1_int_set(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiW(pub u32);

impl SpiW {
    pub const fn reg_buf(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_reg_buf(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiSlave(pub u32);

impl SpiSlave {
    pub const fn reg_clk_mode(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_reg_clk_mode(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn reg_clk_mode_13(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_clk_mode_13(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_rsck_data_out(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_rsck_data_out(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_slv_rdbuf_bitlen_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_slv_rdbuf_bitlen_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_slv_wrbuf_bitlen_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_slv_wrbuf_bitlen_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_slave_mode(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_reg_slave_mode(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_reg_soft_reset(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiSlave1(pub u32);

impl SpiSlave1 {
    pub const fn reg_slv_data_bitlen(self) -> u32 { get(self.0, 0, 18) }
    pub const fn set_reg_slv_data_bitlen(&mut self, value: u32) { set(&mut self.0, 0, 18, value) }
    pub const fn reg_slv_last_command(self) -> u32 { get(self.0, 18, 8) }
    pub const fn set_reg_slv_last_command(&mut self, value: u32) { set(&mut self.0, 18, 8, value) }
    pub const fn reg_slv_last_addr(self) -> u32 { get(self.0, 26, 6) }
    pub const fn set_reg_slv_last_addr(&mut self, value: u32) { set(&mut self.0, 26, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiClkGate(pub u32);

impl SpiClkGate {
    pub const fn reg_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_mst_clk_active(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_mst_clk_active(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_mst_clk_sel(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_mst_clk_sel(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiDate(pub u32);

impl SpiDate {
    pub const fn reg_date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_reg_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RndEcoCs(pub u32);

impl RndEcoCs {
    pub const fn reg_rnd_eco_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_rnd_eco_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rnd_eco_result(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RndEcoLow(pub u32);

impl RndEcoLow {
    pub const fn reg_rnd_eco_low(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_reg_rnd_eco_low(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RndEcoHigh(pub u32);

impl RndEcoHigh {
    pub const fn reg_rnd_eco_high(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_reg_rnd_eco_high(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

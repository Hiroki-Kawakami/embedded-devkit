/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/axi_dma_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct AxiDma {
    address: usize,
}

impl AxiDma {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn in_int_raw_ch(self, n: usize) -> Reg<InIntRawCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x0 + n * 0x68) } }
    pub const fn in_int_st_ch(self, n: usize) -> Reg<InIntStCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x4 + n * 0x68) } }
    pub const fn in_int_ena_ch(self, n: usize) -> Reg<InIntEnaCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x8 + n * 0x68) } }
    pub const fn in_int_clr_ch(self, n: usize) -> Reg<InIntClrCh, W> { assert!(n < 3); unsafe { Reg::new(self.address + 0xc + n * 0x68) } }
    pub const fn in_conf0_ch(self, n: usize) -> Reg<InConf0Ch, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x10 + n * 0x68) } }
    pub const fn in_conf1_ch(self, n: usize) -> Reg<InConf1Ch, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x14 + n * 0x68) } }
    pub const fn infifo_status_ch(self, n: usize) -> Reg<InfifoStatusCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x18 + n * 0x68) } }
    pub const fn in_pop_ch(self, n: usize) -> Reg<InPopCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x1c + n * 0x68) } }
    pub const fn in_link1_ch(self, n: usize) -> Reg<InLink1Ch, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x20 + n * 0x68) } }
    pub const fn in_link2_ch(self, n: usize) -> Reg<InLink2Ch, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x24 + n * 0x68) } }
    pub const fn in_state_ch(self, n: usize) -> Reg<InStateCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x28 + n * 0x68) } }
    pub const fn in_suc_eof_des_addr_ch(self, n: usize) -> Reg<InSucEofDesAddrCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x2c + n * 0x68) } }
    pub const fn in_err_eof_des_addr_ch(self, n: usize) -> Reg<InErrEofDesAddrCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x30 + n * 0x68) } }
    pub const fn in_dscr_ch(self, n: usize) -> Reg<InDscrCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x34 + n * 0x68) } }
    pub const fn in_dscr_bf0_ch(self, n: usize) -> Reg<InDscrBf0Ch, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x38 + n * 0x68) } }
    pub const fn in_dscr_bf1_ch(self, n: usize) -> Reg<InDscrBf1Ch, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x3c + n * 0x68) } }
    pub const fn in_pri_ch(self, n: usize) -> Reg<InPriCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x40 + n * 0x68) } }
    pub const fn in_peri_sel_ch(self, n: usize) -> Reg<InPeriSelCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x44 + n * 0x68) } }
    pub const fn in_crc_init_data_ch(self, n: usize) -> Reg<InCrcInitDataCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x48 + n * 0x68) } }
    pub const fn rx_crc_width_ch(self, n: usize) -> Reg<RxCrcWidthCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x4c + n * 0x68) } }
    pub const fn in_crc_clear_ch(self, n: usize) -> Reg<InCrcClearCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x50 + n * 0x68) } }
    pub const fn in_crc_final_result_ch(self, n: usize) -> Reg<InCrcFinalResultCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x54 + n * 0x68) } }
    pub const fn rx_crc_en_wr_data_ch(self, n: usize) -> Reg<RxCrcEnWrDataCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x58 + n * 0x68) } }
    pub const fn rx_crc_en_addr_ch(self, n: usize) -> Reg<RxCrcEnAddrCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x5c + n * 0x68) } }
    pub const fn rx_crc_data_en_wr_data_ch(self, n: usize) -> Reg<RxCrcDataEnWrDataCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x60 + n * 0x68) } }
    pub const fn rx_crc_data_en_addr_ch(self, n: usize) -> Reg<RxCrcDataEnAddrCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x64 + n * 0x68) } }
    pub const fn out_int_raw_ch(self, n: usize) -> Reg<OutIntRawCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x138 + n * 0x68) } }
    pub const fn out_int_st_ch(self, n: usize) -> Reg<OutIntStCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x13c + n * 0x68) } }
    pub const fn out_int_ena_ch(self, n: usize) -> Reg<OutIntEnaCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x140 + n * 0x68) } }
    pub const fn out_int_clr_ch(self, n: usize) -> Reg<OutIntClrCh, W> { assert!(n < 3); unsafe { Reg::new(self.address + 0x144 + n * 0x68) } }
    pub const fn out_conf0_ch(self, n: usize) -> Reg<OutConf0Ch, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x148 + n * 0x68) } }
    pub const fn out_conf1_ch(self, n: usize) -> Reg<OutConf1Ch, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x14c + n * 0x68) } }
    pub const fn outfifo_status_ch(self, n: usize) -> Reg<OutfifoStatusCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x150 + n * 0x68) } }
    pub const fn out_push_ch(self, n: usize) -> Reg<OutPushCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x154 + n * 0x68) } }
    pub const fn out_link1_ch(self, n: usize) -> Reg<OutLink1Ch, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x158 + n * 0x68) } }
    pub const fn out_link2_ch(self, n: usize) -> Reg<OutLink2Ch, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x15c + n * 0x68) } }
    pub const fn out_state_ch(self, n: usize) -> Reg<OutStateCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x160 + n * 0x68) } }
    pub const fn out_eof_des_addr_ch(self, n: usize) -> Reg<OutEofDesAddrCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x164 + n * 0x68) } }
    pub const fn out_eof_bfr_des_addr_ch(self, n: usize) -> Reg<OutEofBfrDesAddrCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x168 + n * 0x68) } }
    pub const fn out_dscr_ch(self, n: usize) -> Reg<OutDscrCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x16c + n * 0x68) } }
    pub const fn out_dscr_bf0_ch(self, n: usize) -> Reg<OutDscrBf0Ch, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x170 + n * 0x68) } }
    pub const fn out_dscr_bf1_ch(self, n: usize) -> Reg<OutDscrBf1Ch, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x174 + n * 0x68) } }
    pub const fn out_pri_ch(self, n: usize) -> Reg<OutPriCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x178 + n * 0x68) } }
    pub const fn out_peri_sel_ch(self, n: usize) -> Reg<OutPeriSelCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x17c + n * 0x68) } }
    pub const fn out_crc_init_data_ch(self, n: usize) -> Reg<OutCrcInitDataCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x180 + n * 0x68) } }
    pub const fn tx_crc_width_ch(self, n: usize) -> Reg<TxCrcWidthCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x184 + n * 0x68) } }
    pub const fn out_crc_clear_ch(self, n: usize) -> Reg<OutCrcClearCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x188 + n * 0x68) } }
    pub const fn out_crc_final_result_ch(self, n: usize) -> Reg<OutCrcFinalResultCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x18c + n * 0x68) } }
    pub const fn tx_crc_en_wr_data_ch(self, n: usize) -> Reg<TxCrcEnWrDataCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x190 + n * 0x68) } }
    pub const fn tx_crc_en_addr_ch(self, n: usize) -> Reg<TxCrcEnAddrCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x194 + n * 0x68) } }
    pub const fn tx_crc_data_en_wr_data_ch(self, n: usize) -> Reg<TxCrcDataEnWrDataCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x198 + n * 0x68) } }
    pub const fn tx_crc_data_en_addr_ch(self, n: usize) -> Reg<TxCrcDataEnAddrCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x19c + n * 0x68) } }
    pub const fn arb_timeout(self) -> Reg<ArbTimeout, RW> { unsafe { Reg::new(self.address + 0x270) } }
    pub const fn weight_en(self) -> Reg<WeightEn, RW> { unsafe { Reg::new(self.address + 0x274) } }
    pub const fn in_mem_conf(self) -> Reg<InMemConf, RW> { unsafe { Reg::new(self.address + 0x278) } }
    pub const fn intr_mem_start_addr(self) -> Reg<IntrMemStartAddr, RW> { unsafe { Reg::new(self.address + 0x27c) } }
    pub const fn intr_mem_end_addr(self) -> Reg<IntrMemEndAddr, RW> { unsafe { Reg::new(self.address + 0x280) } }
    pub const fn extr_mem_start_addr(self) -> Reg<ExtrMemStartAddr, RW> { unsafe { Reg::new(self.address + 0x284) } }
    pub const fn extr_mem_end_addr(self) -> Reg<ExtrMemEndAddr, RW> { unsafe { Reg::new(self.address + 0x288) } }
    pub const fn in_reset_avail_ch(self, n: usize) -> Reg<InResetAvailCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x28c + n * 0x4) } }
    pub const fn out_reset_avail_ch(self, n: usize) -> Reg<OutResetAvailCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x298 + n * 0x4) } }
    pub const fn misc_conf(self) -> Reg<MiscConf, RW> { unsafe { Reg::new(self.address + 0x2a8) } }
    pub const fn rdn_result(self) -> Reg<RdnResult, RW> { unsafe { Reg::new(self.address + 0x2ac) } }
    pub const fn rdn_eco_high(self) -> Reg<RdnEcoHigh, RW> { unsafe { Reg::new(self.address + 0x2b0) } }
    pub const fn rdn_eco_low(self) -> Reg<RdnEcoLow, RW> { unsafe { Reg::new(self.address + 0x2b4) } }
    pub const fn wresp_cnt(self) -> Reg<WrespCnt, R> { unsafe { Reg::new(self.address + 0x2b8) } }
    pub const fn rresp_cnt(self) -> Reg<RrespCnt, R> { unsafe { Reg::new(self.address + 0x2bc) } }
    pub const fn infifo_status1_ch(self, n: usize) -> Reg<InfifoStatus1Ch, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x2c0 + n * 0x4) } }
    pub const fn outfifo_status1_ch(self, n: usize) -> Reg<OutfifoStatus1Ch, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x2cc + n * 0x4) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x2d8) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InIntRawCh(pub u32);

impl InIntRawCh {
    pub const fn in_done_ch_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_in_done_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn in_suc_eof_ch_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_in_suc_eof_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn in_err_eof_ch_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_in_err_eof_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn in_dscr_err_ch_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_in_dscr_err_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn in_dscr_empty_ch_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_in_dscr_empty_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn infifo_l1_ovf_ch_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_infifo_l1_ovf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn infifo_l1_udf_ch_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_infifo_l1_udf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn infifo_l2_ovf_ch_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_infifo_l2_ovf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn infifo_l2_udf_ch_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_infifo_l2_udf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn infifo_l3_ovf_ch_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_infifo_l3_ovf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn infifo_l3_udf_ch_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_infifo_l3_udf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InIntStCh(pub u32);

impl InIntStCh {
    pub const fn in_done_ch_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn in_suc_eof_ch_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn in_err_eof_ch_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn in_dscr_err_ch_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn in_dscr_empty_ch_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn infifo_ovf_ch_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn infifo_udf_ch_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn infifo_l1_ovf_ch_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn infifo_l1_udf_ch_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn infifo_l3_ovf_ch_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn infifo_l3_udf_ch_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InIntEnaCh(pub u32);

impl InIntEnaCh {
    pub const fn in_done_ch_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_in_done_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn in_suc_eof_ch_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_in_suc_eof_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn in_err_eof_ch_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_in_err_eof_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn in_dscr_err_ch_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_in_dscr_err_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn in_dscr_empty_ch_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_in_dscr_empty_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn infifo_l1_ovf_ch_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_infifo_l1_ovf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn infifo_l1_udf_ch_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_infifo_l1_udf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn infifo_l2_ovf_ch_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_infifo_l2_ovf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn infifo_l2_udf_ch_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_infifo_l2_udf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn infifo_l3_ovf_ch_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_infifo_l3_ovf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn infifo_l3_udf_ch_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_infifo_l3_udf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InIntClrCh(pub u32);

impl InIntClrCh {
    pub const fn set_in_done_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_in_suc_eof_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_in_err_eof_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_in_dscr_err_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_in_dscr_empty_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_infifo_l1_ovf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_infifo_l1_udf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_infifo_l2_ovf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_infifo_l2_udf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_infifo_l3_ovf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_infifo_l3_udf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InConf0Ch(pub u32);

impl InConf0Ch {
    pub const fn in_rst_ch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_in_rst_ch(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn in_loop_test_ch(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_in_loop_test_ch(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mem_trans_en_ch(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mem_trans_en_ch(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn in_etm_en_ch(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_in_etm_en_ch(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn in_burst_size_sel_ch(self) -> u32 { get(self.0, 4, 3) }
    pub const fn set_in_burst_size_sel_ch(&mut self, value: u32) { set(&mut self.0, 4, 3, value) }
    pub const fn in_cmd_disable_ch(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_in_cmd_disable_ch(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn in_ecc_aec_en_ch(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_in_ecc_aec_en_ch(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn indscr_burst_en_ch(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_indscr_burst_en_ch(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InConf1Ch(pub u32);

impl InConf1Ch {
    pub const fn in_check_owner_ch(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_in_check_owner_ch(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InfifoStatusCh(pub u32);

impl InfifoStatusCh {
    pub const fn infifo_l3_full_ch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn infifo_l3_empty_ch(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn infifo_l3_cnt_ch(self) -> u32 { get(self.0, 2, 6) }
    pub const fn infifo_l3_udf_ch(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn infifo_l3_ovf_ch(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn infifo_l1_full_ch(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn infifo_l1_empty_ch(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn infifo_l1_udf_ch(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn infifo_l1_ovf_ch(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn infifo_l2_full_ch(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn infifo_l2_empty_ch(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn infifo_l2_udf_ch(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn infifo_l2_ovf_ch(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn in_remain_under_1b_ch(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn in_remain_under_2b_ch(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn in_remain_under_3b_ch(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn in_remain_under_4b_ch(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn in_remain_under_5b_ch(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn in_remain_under_6b_ch(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn in_remain_under_7b_ch(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn in_remain_under_8b_ch(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn in_buf_hungry_ch(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InPopCh(pub u32);

impl InPopCh {
    pub const fn infifo_rdata_ch(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_infifo_pop_ch(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InLink1Ch(pub u32);

impl InLink1Ch {
    pub const fn inlink_auto_ret_ch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_inlink_auto_ret_ch(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_inlink_stop_ch(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_inlink_start_ch(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_inlink_restart_ch(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn inlink_park_ch(self) -> bool { get(self.0, 4, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InLink2Ch(pub u32);

impl InLink2Ch {
    pub const fn inlink_addr_ch(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_inlink_addr_ch(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InStateCh(pub u32);

impl InStateCh {
    pub const fn inlink_dscr_addr_ch(self) -> u32 { get(self.0, 0, 18) }
    pub const fn in_dscr_state_ch(self) -> u32 { get(self.0, 18, 2) }
    pub const fn in_state_ch(self) -> u32 { get(self.0, 20, 3) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InSucEofDesAddrCh(pub u32);

impl InSucEofDesAddrCh {
    pub const fn in_suc_eof_des_addr_ch(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InErrEofDesAddrCh(pub u32);

impl InErrEofDesAddrCh {
    pub const fn in_err_eof_des_addr_ch(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InDscrCh(pub u32);

impl InDscrCh {
    pub const fn inlink_dscr_ch(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InDscrBf0Ch(pub u32);

impl InDscrBf0Ch {
    pub const fn inlink_dscr_bf0_ch(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InDscrBf1Ch(pub u32);

impl InDscrBf1Ch {
    pub const fn inlink_dscr_bf1_ch(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InPriCh(pub u32);

impl InPriCh {
    pub const fn rx_pri_ch(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_rx_pri_ch(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn rx_ch_arb_weigh_ch(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_rx_ch_arb_weigh_ch(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn rx_arb_weigh_opt_dir_ch(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_rx_arb_weigh_opt_dir_ch(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InPeriSelCh(pub u32);

impl InPeriSelCh {
    pub const fn peri_in_sel_ch(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_peri_in_sel_ch(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InCrcInitDataCh(pub u32);

impl InCrcInitDataCh {
    pub const fn in_crc_init_data_ch(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_in_crc_init_data_ch(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxCrcWidthCh(pub u32);

impl RxCrcWidthCh {
    pub const fn rx_crc_width_ch(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_rx_crc_width_ch(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn rx_crc_latch_flag_ch(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rx_crc_latch_flag_ch(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InCrcClearCh(pub u32);

impl InCrcClearCh {
    pub const fn in_crc_clear_ch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_in_crc_clear_ch(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InCrcFinalResultCh(pub u32);

impl InCrcFinalResultCh {
    pub const fn in_crc_final_result_ch(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxCrcEnWrDataCh(pub u32);

impl RxCrcEnWrDataCh {
    pub const fn rx_crc_en_wr_data_ch(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rx_crc_en_wr_data_ch(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxCrcEnAddrCh(pub u32);

impl RxCrcEnAddrCh {
    pub const fn rx_crc_en_addr_ch(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rx_crc_en_addr_ch(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxCrcDataEnWrDataCh(pub u32);

impl RxCrcDataEnWrDataCh {
    pub const fn rx_crc_data_en_wr_data_ch(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_rx_crc_data_en_wr_data_ch(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxCrcDataEnAddrCh(pub u32);

impl RxCrcDataEnAddrCh {
    pub const fn rx_crc_data_en_addr_ch(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rx_crc_data_en_addr_ch(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutIntRawCh(pub u32);

impl OutIntRawCh {
    pub const fn out_done_ch_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_out_done_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn out_eof_ch_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_out_eof_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn out_dscr_err_ch_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_out_dscr_err_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn out_total_eof_ch_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_out_total_eof_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn outfifo_l1_ovf_ch_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_outfifo_l1_ovf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn outfifo_l1_udf_ch_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_outfifo_l1_udf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn outfifo_l2_ovf_ch_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_outfifo_l2_ovf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn outfifo_l2_udf_ch_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_outfifo_l2_udf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn outfifo_l3_ovf_ch_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_outfifo_l3_ovf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn outfifo_l3_udf_ch_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_outfifo_l3_udf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutIntStCh(pub u32);

impl OutIntStCh {
    pub const fn out_done_ch_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn out_eof_ch_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn out_dscr_err_ch_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn out_total_eof_ch_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn outfifo_ovf_ch_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn outfifo_udf_ch_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn outfifo_l1_ovf_ch_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn outfifo_l1_udf_ch_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn outfifo_l3_ovf_ch_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn outfifo_l3_udf_ch_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutIntEnaCh(pub u32);

impl OutIntEnaCh {
    pub const fn out_done_ch_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_out_done_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn out_eof_ch_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_out_eof_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn out_dscr_err_ch_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_out_dscr_err_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn out_total_eof_ch_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_out_total_eof_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn outfifo_l1_ovf_ch_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_outfifo_l1_ovf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn outfifo_l1_udf_ch_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_outfifo_l1_udf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn outfifo_l2_ovf_ch_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_outfifo_l2_ovf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn outfifo_l2_udf_ch_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_outfifo_l2_udf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn outfifo_l3_ovf_ch_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_outfifo_l3_ovf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn outfifo_l3_udf_ch_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_outfifo_l3_udf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutIntClrCh(pub u32);

impl OutIntClrCh {
    pub const fn set_out_done_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_out_eof_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_out_dscr_err_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_out_total_eof_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_outfifo_l1_ovf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_outfifo_l1_udf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_outfifo_l2_ovf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_outfifo_l2_udf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_outfifo_l3_ovf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_outfifo_l3_udf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutConf0Ch(pub u32);

impl OutConf0Ch {
    pub const fn out_rst_ch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_out_rst_ch(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn out_loop_test_ch(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_out_loop_test_ch(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn out_auto_wrback_ch(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_out_auto_wrback_ch(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn out_eof_mode_ch(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_out_eof_mode_ch(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn out_etm_en_ch(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_out_etm_en_ch(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn out_burst_size_sel_ch(self) -> u32 { get(self.0, 5, 3) }
    pub const fn set_out_burst_size_sel_ch(&mut self, value: u32) { set(&mut self.0, 5, 3, value) }
    pub const fn out_cmd_disable_ch(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_out_cmd_disable_ch(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn out_ecc_aec_en_ch(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_out_ecc_aec_en_ch(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn outdscr_burst_en_ch(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_outdscr_burst_en_ch(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutConf1Ch(pub u32);

impl OutConf1Ch {
    pub const fn out_check_owner_ch(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_out_check_owner_ch(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutfifoStatusCh(pub u32);

impl OutfifoStatusCh {
    pub const fn outfifo_l3_full_ch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn outfifo_l3_empty_ch(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn outfifo_l3_cnt_ch(self) -> u32 { get(self.0, 2, 6) }
    pub const fn outfifo_l3_udf_ch(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn outfifo_l3_ovf_ch(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn outfifo_l1_full_ch(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn outfifo_l1_empty_ch(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn outfifo_l1_udf_ch(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn outfifo_l1_ovf_ch(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn outfifo_l2_full_ch(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn outfifo_l2_empty_ch(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn outfifo_l2_udf_ch(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn outfifo_l2_ovf_ch(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn out_remain_under_1b_ch(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn out_remain_under_2b_ch(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn out_remain_under_3b_ch(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn out_remain_under_4b_ch(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn out_remain_under_5b_ch(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn out_remain_under_6b_ch(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn out_remain_under_7b_ch(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn out_remain_under_8b_ch(self) -> bool { get(self.0, 30, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutPushCh(pub u32);

impl OutPushCh {
    pub const fn outfifo_wdata_ch(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_outfifo_wdata_ch(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn set_outfifo_push_ch(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutLink1Ch(pub u32);

impl OutLink1Ch {
    pub const fn set_outlink_stop_ch(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_outlink_start_ch(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_outlink_restart_ch(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn outlink_park_ch(self) -> bool { get(self.0, 3, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutLink2Ch(pub u32);

impl OutLink2Ch {
    pub const fn outlink_addr_ch(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_outlink_addr_ch(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutStateCh(pub u32);

impl OutStateCh {
    pub const fn outlink_dscr_addr_ch(self) -> u32 { get(self.0, 0, 18) }
    pub const fn out_dscr_state_ch(self) -> u32 { get(self.0, 18, 2) }
    pub const fn out_state_ch(self) -> u32 { get(self.0, 20, 3) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutEofDesAddrCh(pub u32);

impl OutEofDesAddrCh {
    pub const fn out_eof_des_addr_ch(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutEofBfrDesAddrCh(pub u32);

impl OutEofBfrDesAddrCh {
    pub const fn out_eof_bfr_des_addr_ch(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutDscrCh(pub u32);

impl OutDscrCh {
    pub const fn outlink_dscr_ch(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutDscrBf0Ch(pub u32);

impl OutDscrBf0Ch {
    pub const fn outlink_dscr_bf0_ch(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutDscrBf1Ch(pub u32);

impl OutDscrBf1Ch {
    pub const fn outlink_dscr_bf1_ch(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutPriCh(pub u32);

impl OutPriCh {
    pub const fn tx_pri_ch(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_tx_pri_ch(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn tx_ch_arb_weigh_ch(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_tx_ch_arb_weigh_ch(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn tx_arb_weigh_opt_dir_ch(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_tx_arb_weigh_opt_dir_ch(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutPeriSelCh(pub u32);

impl OutPeriSelCh {
    pub const fn peri_out_sel_ch(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_peri_out_sel_ch(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutCrcInitDataCh(pub u32);

impl OutCrcInitDataCh {
    pub const fn out_crc_init_data_ch(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_out_crc_init_data_ch(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxCrcWidthCh(pub u32);

impl TxCrcWidthCh {
    pub const fn tx_crc_width_ch(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_tx_crc_width_ch(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn tx_crc_latch_flag_ch(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_tx_crc_latch_flag_ch(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutCrcClearCh(pub u32);

impl OutCrcClearCh {
    pub const fn out_crc_clear_ch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_out_crc_clear_ch(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutCrcFinalResultCh(pub u32);

impl OutCrcFinalResultCh {
    pub const fn out_crc_final_result_ch(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxCrcEnWrDataCh(pub u32);

impl TxCrcEnWrDataCh {
    pub const fn tx_crc_en_wr_data_ch(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_tx_crc_en_wr_data_ch(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxCrcEnAddrCh(pub u32);

impl TxCrcEnAddrCh {
    pub const fn tx_crc_en_addr_ch(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_tx_crc_en_addr_ch(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxCrcDataEnWrDataCh(pub u32);

impl TxCrcDataEnWrDataCh {
    pub const fn tx_crc_data_en_wr_data_ch(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_tx_crc_data_en_wr_data_ch(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxCrcDataEnAddrCh(pub u32);

impl TxCrcDataEnAddrCh {
    pub const fn tx_crc_data_en_addr_ch(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_tx_crc_data_en_addr_ch(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ArbTimeout(pub u32);

impl ArbTimeout {
    pub const fn arb_timeout_tx(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_arb_timeout_tx(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn arb_timeout_rx(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_arb_timeout_rx(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WeightEn(pub u32);

impl WeightEn {
    pub const fn weight_en_tx(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_weight_en_tx(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn weight_en_rx(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_weight_en_rx(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InMemConf(pub u32);

impl InMemConf {
    pub const fn in_mem_clk_force_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_in_mem_clk_force_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn in_mem_force_pu(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_in_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn in_mem_force_pd(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_in_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn out_mem_clk_force_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_out_mem_clk_force_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn out_mem_force_pu(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_out_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn out_mem_force_pd(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_out_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntrMemStartAddr(pub u32);

impl IntrMemStartAddr {
    pub const fn access_intr_mem_start_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_access_intr_mem_start_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntrMemEndAddr(pub u32);

impl IntrMemEndAddr {
    pub const fn access_intr_mem_end_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_access_intr_mem_end_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ExtrMemStartAddr(pub u32);

impl ExtrMemStartAddr {
    pub const fn access_extr_mem_start_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_access_extr_mem_start_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ExtrMemEndAddr(pub u32);

impl ExtrMemEndAddr {
    pub const fn access_extr_mem_end_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_access_extr_mem_end_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InResetAvailCh(pub u32);

impl InResetAvailCh {
    pub const fn in_reset_avail_ch(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutResetAvailCh(pub u32);

impl OutResetAvailCh {
    pub const fn out_reset_avail_ch(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MiscConf(pub u32);

impl MiscConf {
    pub const fn axim_rst_wr_inter(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_axim_rst_wr_inter(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn axim_rst_rd_inter(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_axim_rst_rd_inter(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn arb_pri_dis(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_arb_pri_dis(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn clk_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdnResult(pub u32);

impl RdnResult {
    pub const fn rdn_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rdn_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rdn_result(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdnEcoHigh(pub u32);

impl RdnEcoHigh {
    pub const fn rdn_eco_high(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rdn_eco_high(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdnEcoLow(pub u32);

impl RdnEcoLow {
    pub const fn rdn_eco_low(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rdn_eco_low(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WrespCnt(pub u32);

impl WrespCnt {
    pub const fn wresp_cnt(self) -> u32 { get(self.0, 0, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RrespCnt(pub u32);

impl RrespCnt {
    pub const fn rresp_cnt(self) -> u32 { get(self.0, 0, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InfifoStatus1Ch(pub u32);

impl InfifoStatus1Ch {
    pub const fn l1infifo_cnt_ch(self) -> u32 { get(self.0, 0, 6) }
    pub const fn l2infifo_cnt_ch(self) -> u32 { get(self.0, 6, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutfifoStatus1Ch(pub u32);

impl OutfifoStatus1Ch {
    pub const fn l1outfifo_cnt_ch(self) -> u32 { get(self.0, 0, 6) }
    pub const fn l2outfifo_cnt_ch(self) -> u32 { get(self.0, 6, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

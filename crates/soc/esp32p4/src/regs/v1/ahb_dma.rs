/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/ahb_dma_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct AhbDma {
    address: usize,
}

impl AhbDma {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn in_int_raw_ch(self, n: usize) -> Reg<InIntRawCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x0 + n * 0x10) } }
    pub const fn in_int_st_ch(self, n: usize) -> Reg<InIntStCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x4 + n * 0x10) } }
    pub const fn in_int_ena_ch(self, n: usize) -> Reg<InIntEnaCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x8 + n * 0x10) } }
    pub const fn in_int_clr_ch(self, n: usize) -> Reg<InIntClrCh, W> { assert!(n < 3); unsafe { Reg::new(self.address + 0xc + n * 0x10) } }
    pub const fn out_int_raw_ch(self, n: usize) -> Reg<OutIntRawCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x30 + n * 0x10) } }
    pub const fn out_int_st_ch(self, n: usize) -> Reg<OutIntStCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x34 + n * 0x10) } }
    pub const fn out_int_ena_ch(self, n: usize) -> Reg<OutIntEnaCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x38 + n * 0x10) } }
    pub const fn out_int_clr_ch(self, n: usize) -> Reg<OutIntClrCh, W> { assert!(n < 3); unsafe { Reg::new(self.address + 0x3c + n * 0x10) } }
    pub const fn ahb_test(self) -> Reg<AhbTest, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn misc_conf(self) -> Reg<MiscConf, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn in_conf0_ch(self, n: usize) -> Reg<InConf0Ch, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x70 + n * 0xc0) } }
    pub const fn in_conf1_ch(self, n: usize) -> Reg<InConf1Ch, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x74 + n * 0xc0) } }
    pub const fn infifo_status_ch(self, n: usize) -> Reg<InfifoStatusCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x78 + n * 0xc0) } }
    pub const fn in_pop_ch(self, n: usize) -> Reg<InPopCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x7c + n * 0xc0) } }
    pub const fn in_link_ch(self, n: usize) -> Reg<InLinkCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x80 + n * 0xc0) } }
    pub const fn in_state_ch(self, n: usize) -> Reg<InStateCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x84 + n * 0xc0) } }
    pub const fn in_suc_eof_des_addr_ch(self, n: usize) -> Reg<InSucEofDesAddrCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x88 + n * 0xc0) } }
    pub const fn in_err_eof_des_addr_ch(self, n: usize) -> Reg<InErrEofDesAddrCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x8c + n * 0xc0) } }
    pub const fn in_dscr_ch(self, n: usize) -> Reg<InDscrCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x90 + n * 0xc0) } }
    pub const fn in_dscr_bf0_ch(self, n: usize) -> Reg<InDscrBf0Ch, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x94 + n * 0xc0) } }
    pub const fn in_dscr_bf1_ch(self, n: usize) -> Reg<InDscrBf1Ch, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x98 + n * 0xc0) } }
    pub const fn in_pri_ch(self, n: usize) -> Reg<InPriCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x9c + n * 0xc0) } }
    pub const fn in_peri_sel_ch(self, n: usize) -> Reg<InPeriSelCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0xa0 + n * 0xc0) } }
    pub const fn out_conf0_ch(self, n: usize) -> Reg<OutConf0Ch, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0xd0 + n * 0xc0) } }
    pub const fn out_conf1_ch(self, n: usize) -> Reg<OutConf1Ch, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0xd4 + n * 0xc0) } }
    pub const fn outfifo_status_ch(self, n: usize) -> Reg<OutfifoStatusCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0xd8 + n * 0xc0) } }
    pub const fn out_push_ch(self, n: usize) -> Reg<OutPushCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0xdc + n * 0xc0) } }
    pub const fn out_link_ch(self, n: usize) -> Reg<OutLinkCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0xe0 + n * 0xc0) } }
    pub const fn out_state_ch(self, n: usize) -> Reg<OutStateCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0xe4 + n * 0xc0) } }
    pub const fn out_eof_des_addr_ch(self, n: usize) -> Reg<OutEofDesAddrCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0xe8 + n * 0xc0) } }
    pub const fn out_eof_bfr_des_addr_ch(self, n: usize) -> Reg<OutEofBfrDesAddrCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0xec + n * 0xc0) } }
    pub const fn out_dscr_ch(self, n: usize) -> Reg<OutDscrCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0xf0 + n * 0xc0) } }
    pub const fn out_dscr_bf0_ch(self, n: usize) -> Reg<OutDscrBf0Ch, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0xf4 + n * 0xc0) } }
    pub const fn out_dscr_bf1_ch(self, n: usize) -> Reg<OutDscrBf1Ch, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0xf8 + n * 0xc0) } }
    pub const fn out_pri_ch(self, n: usize) -> Reg<OutPriCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0xfc + n * 0xc0) } }
    pub const fn out_peri_sel_ch(self, n: usize) -> Reg<OutPeriSelCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x100 + n * 0xc0) } }
    pub const fn out_crc_init_data_ch(self, n: usize) -> Reg<OutCrcInitDataCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x2bc + n * 0x28) } }
    pub const fn tx_crc_width_ch(self, n: usize) -> Reg<TxCrcWidthCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x2c0 + n * 0x28) } }
    pub const fn out_crc_clear_ch(self, n: usize) -> Reg<OutCrcClearCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x2c4 + n * 0x28) } }
    pub const fn out_crc_final_result_ch(self, n: usize) -> Reg<OutCrcFinalResultCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x2c8 + n * 0x28) } }
    pub const fn tx_crc_en_wr_data_ch(self, n: usize) -> Reg<TxCrcEnWrDataCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x2cc + n * 0x28) } }
    pub const fn tx_crc_en_addr_ch(self, n: usize) -> Reg<TxCrcEnAddrCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x2d0 + n * 0x28) } }
    pub const fn tx_crc_data_en_wr_data_ch(self, n: usize) -> Reg<TxCrcDataEnWrDataCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x2d4 + n * 0x28) } }
    pub const fn tx_crc_data_en_addr_ch(self, n: usize) -> Reg<TxCrcDataEnAddrCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x2d8 + n * 0x28) } }
    pub const fn tx_ch_arb_weigh_ch(self, n: usize) -> Reg<TxChArbWeighCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x2dc + n * 0x28) } }
    pub const fn tx_arb_weigh_opt_dir_ch(self, n: usize) -> Reg<TxArbWeighOptDirCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x2e0 + n * 0x28) } }
    pub const fn in_crc_init_data_ch(self, n: usize) -> Reg<InCrcInitDataCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x334 + n * 0x28) } }
    pub const fn rx_crc_width_ch(self, n: usize) -> Reg<RxCrcWidthCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x338 + n * 0x28) } }
    pub const fn in_crc_clear_ch(self, n: usize) -> Reg<InCrcClearCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x33c + n * 0x28) } }
    pub const fn in_crc_final_result_ch(self, n: usize) -> Reg<InCrcFinalResultCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x340 + n * 0x28) } }
    pub const fn rx_crc_en_wr_data_ch(self, n: usize) -> Reg<RxCrcEnWrDataCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x344 + n * 0x28) } }
    pub const fn rx_crc_en_addr_ch(self, n: usize) -> Reg<RxCrcEnAddrCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x348 + n * 0x28) } }
    pub const fn rx_crc_data_en_wr_data_ch(self, n: usize) -> Reg<RxCrcDataEnWrDataCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x34c + n * 0x28) } }
    pub const fn rx_crc_data_en_addr_ch(self, n: usize) -> Reg<RxCrcDataEnAddrCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x350 + n * 0x28) } }
    pub const fn rx_ch_arb_weigh_ch(self, n: usize) -> Reg<RxChArbWeighCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x354 + n * 0x28) } }
    pub const fn rx_arb_weigh_opt_dir_ch(self, n: usize) -> Reg<RxArbWeighOptDirCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x358 + n * 0x28) } }
    pub const fn in_link_addr_ch(self, n: usize) -> Reg<InLinkAddrCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x3ac + n * 0x4) } }
    pub const fn out_link_addr_ch(self, n: usize) -> Reg<OutLinkAddrCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x3b8 + n * 0x4) } }
    pub const fn intr_mem_start_addr(self) -> Reg<IntrMemStartAddr, RW> { unsafe { Reg::new(self.address + 0x3c4) } }
    pub const fn intr_mem_end_addr(self) -> Reg<IntrMemEndAddr, RW> { unsafe { Reg::new(self.address + 0x3c8) } }
    pub const fn arb_timeout_tx(self) -> Reg<ArbTimeoutTx, RW> { unsafe { Reg::new(self.address + 0x3cc) } }
    pub const fn arb_timeout_rx(self) -> Reg<ArbTimeoutRx, RW> { unsafe { Reg::new(self.address + 0x3d0) } }
    pub const fn weight_en_tx(self) -> Reg<WeightEnTx, RW> { unsafe { Reg::new(self.address + 0x3d4) } }
    pub const fn weight_en_rx(self) -> Reg<WeightEnRx, RW> { unsafe { Reg::new(self.address + 0x3d8) } }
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
    pub const fn infifo_ovf_ch_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_infifo_ovf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn infifo_udf_ch_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_infifo_udf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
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
    pub const fn infifo_ovf_ch_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_infifo_ovf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn infifo_udf_ch_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_infifo_udf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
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
    pub const fn set_infifo_ovf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_infifo_udf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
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
    pub const fn outfifo_ovf_ch_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_outfifo_ovf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn outfifo_udf_ch_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_outfifo_udf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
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
    pub const fn outfifo_ovf_ch_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_outfifo_ovf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn outfifo_udf_ch_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_outfifo_udf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutIntClrCh(pub u32);

impl OutIntClrCh {
    pub const fn set_out_done_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_out_eof_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_out_dscr_err_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_out_total_eof_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_outfifo_ovf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_outfifo_udf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AhbTest(pub u32);

impl AhbTest {
    pub const fn ahb_testmode(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_ahb_testmode(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn ahb_testaddr(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_ahb_testaddr(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MiscConf(pub u32);

impl MiscConf {
    pub const fn ahbm_rst_inter(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ahbm_rst_inter(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn arb_pri_dis(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_arb_pri_dis(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn clk_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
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
pub struct InConf0Ch(pub u32);

impl InConf0Ch {
    pub const fn in_rst_ch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_in_rst_ch(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn in_loop_test_ch(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_in_loop_test_ch(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn indscr_burst_en_ch(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_indscr_burst_en_ch(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn in_data_burst_en_ch(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_in_data_burst_en_ch(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mem_trans_en_ch(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_mem_trans_en_ch(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn in_etm_en_ch(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_in_etm_en_ch(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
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
    pub const fn infifo_full_ch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn infifo_empty_ch(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn infifo_cnt_ch(self) -> u32 { get(self.0, 2, 6) }
    pub const fn in_remain_under_1b_ch(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn in_remain_under_2b_ch(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn in_remain_under_3b_ch(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn in_remain_under_4b_ch(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn in_buf_hungry_ch(self) -> bool { get(self.0, 27, 1) != 0 }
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
pub struct InLinkCh(pub u32);

impl InLinkCh {
    pub const fn inlink_auto_ret_ch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_inlink_auto_ret_ch(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_inlink_stop_ch(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_inlink_start_ch(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_inlink_restart_ch(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn inlink_park_ch(self) -> bool { get(self.0, 4, 1) != 0 }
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
    pub const fn outdscr_burst_en_ch(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_outdscr_burst_en_ch(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn out_data_burst_en_ch(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_out_data_burst_en_ch(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn out_etm_en_ch(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_out_etm_en_ch(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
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
    pub const fn outfifo_full_ch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn outfifo_empty_ch(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn outfifo_cnt_ch(self) -> u32 { get(self.0, 2, 6) }
    pub const fn out_remain_under_1b_ch(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn out_remain_under_2b_ch(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn out_remain_under_3b_ch(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn out_remain_under_4b_ch(self) -> bool { get(self.0, 26, 1) != 0 }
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
pub struct OutLinkCh(pub u32);

impl OutLinkCh {
    pub const fn set_outlink_stop_ch(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_outlink_start_ch(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_outlink_restart_ch(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn outlink_park_ch(self) -> bool { get(self.0, 3, 1) != 0 }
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
    pub const fn tx_crc_data_en_wr_data_ch(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_tx_crc_data_en_wr_data_ch(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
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
pub struct TxChArbWeighCh(pub u32);

impl TxChArbWeighCh {
    pub const fn tx_ch_arb_weigh_ch(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_tx_ch_arb_weigh_ch(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxArbWeighOptDirCh(pub u32);

impl TxArbWeighOptDirCh {
    pub const fn tx_arb_weigh_opt_dir_ch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tx_arb_weigh_opt_dir_ch(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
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
    pub const fn rx_crc_data_en_wr_data_ch(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_rx_crc_data_en_wr_data_ch(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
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
pub struct RxChArbWeighCh(pub u32);

impl RxChArbWeighCh {
    pub const fn rx_ch_arb_weigh_ch(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_rx_ch_arb_weigh_ch(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxArbWeighOptDirCh(pub u32);

impl RxArbWeighOptDirCh {
    pub const fn rx_arb_weigh_opt_dir_ch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rx_arb_weigh_opt_dir_ch(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InLinkAddrCh(pub u32);

impl InLinkAddrCh {
    pub const fn inlink_addr_ch(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_inlink_addr_ch(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutLinkAddrCh(pub u32);

impl OutLinkAddrCh {
    pub const fn outlink_addr_ch(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_outlink_addr_ch(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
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
pub struct ArbTimeoutTx(pub u32);

impl ArbTimeoutTx {
    pub const fn arb_timeout_tx(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_arb_timeout_tx(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ArbTimeoutRx(pub u32);

impl ArbTimeoutRx {
    pub const fn arb_timeout_rx(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_arb_timeout_rx(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WeightEnTx(pub u32);

impl WeightEnTx {
    pub const fn weight_en_tx(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_weight_en_tx(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WeightEnRx(pub u32);

impl WeightEnRx {
    pub const fn weight_en_rx(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_weight_en_rx(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

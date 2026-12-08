/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/dma2d_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Dma2d {
    address: usize,
}

impl Dma2d {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn out_conf0_ch(self, n: usize) -> Reg<OutConf0Ch, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x0 + n * 0x100) } }
    pub const fn out_int_raw_ch(self, n: usize) -> Reg<OutIntRawCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x4 + n * 0x100) } }
    pub const fn out_int_ena_ch(self, n: usize) -> Reg<OutIntEnaCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x8 + n * 0x100) } }
    pub const fn out_int_st_ch(self, n: usize) -> Reg<OutIntStCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0xc + n * 0x100) } }
    pub const fn out_int_clr_ch(self, n: usize) -> Reg<OutIntClrCh, W> { assert!(n < 3); unsafe { Reg::new(self.address + 0x10 + n * 0x100) } }
    pub const fn outfifo_status_ch(self, n: usize) -> Reg<OutfifoStatusCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x14 + n * 0x100) } }
    pub const fn out_push_ch(self, n: usize) -> Reg<OutPushCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x18 + n * 0x100) } }
    pub const fn out_link_conf_ch(self, n: usize) -> Reg<OutLinkConfCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x1c + n * 0x100) } }
    pub const fn out_link_addr_ch(self, n: usize) -> Reg<OutLinkAddrCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x20 + n * 0x100) } }
    pub const fn out_state_ch(self, n: usize) -> Reg<OutStateCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x24 + n * 0x100) } }
    pub const fn out_eof_des_addr_ch(self, n: usize) -> Reg<OutEofDesAddrCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x28 + n * 0x100) } }
    pub const fn out_dscr_ch(self, n: usize) -> Reg<OutDscrCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x2c + n * 0x100) } }
    pub const fn out_dscr_bf0_ch(self, n: usize) -> Reg<OutDscrBf0Ch, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x30 + n * 0x100) } }
    pub const fn out_dscr_bf1_ch(self, n: usize) -> Reg<OutDscrBf1Ch, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x34 + n * 0x100) } }
    pub const fn out_peri_sel_ch(self, n: usize) -> Reg<OutPeriSelCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x38 + n * 0x100) } }
    pub const fn out_arb_ch(self, n: usize) -> Reg<OutArbCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x3c + n * 0x100) } }
    pub const fn out_ro_status_ch(self, n: usize) -> Reg<OutRoStatusCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x40 + n * 0x100) } }
    pub const fn out_ro_pd_conf_ch0(self) -> Reg<OutRoPdConfCh0, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn out_color_convert_ch(self, n: usize) -> Reg<OutColorConvertCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x48 + n * 0x100) } }
    pub const fn out_scramble_ch(self, n: usize) -> Reg<OutScrambleCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x4c + n * 0x100) } }
    pub const fn out_color_param0_ch(self, n: usize) -> Reg<OutColorParam0Ch, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x50 + n * 0x100) } }
    pub const fn out_color_param1_ch(self, n: usize) -> Reg<OutColorParam1Ch, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x54 + n * 0x100) } }
    pub const fn out_color_param2_ch(self, n: usize) -> Reg<OutColorParam2Ch, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x58 + n * 0x100) } }
    pub const fn out_color_param3_ch(self, n: usize) -> Reg<OutColorParam3Ch, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x5c + n * 0x100) } }
    pub const fn out_color_param4_ch(self, n: usize) -> Reg<OutColorParam4Ch, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x60 + n * 0x100) } }
    pub const fn out_color_param5_ch(self, n: usize) -> Reg<OutColorParam5Ch, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x64 + n * 0x100) } }
    pub const fn out_etm_conf_ch(self, n: usize) -> Reg<OutEtmConfCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x68 + n * 0x100) } }
    pub const fn out_dscr_port_blk_ch(self, n: usize) -> Reg<OutDscrPortBlkCh, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x6c + n * 0x100) } }
    pub const fn in_conf0_ch(self, n: usize) -> Reg<InConf0Ch, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x500 + n * 0x100) } }
    pub const fn in_int_raw_ch(self, n: usize) -> Reg<InIntRawCh, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x504 + n * 0x100) } }
    pub const fn in_int_ena_ch(self, n: usize) -> Reg<InIntEnaCh, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x508 + n * 0x100) } }
    pub const fn in_int_st_ch(self, n: usize) -> Reg<InIntStCh, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x50c + n * 0x100) } }
    pub const fn in_int_clr_ch(self, n: usize) -> Reg<InIntClrCh, W> { assert!(n < 2); unsafe { Reg::new(self.address + 0x510 + n * 0x100) } }
    pub const fn infifo_status_ch(self, n: usize) -> Reg<InfifoStatusCh, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x514 + n * 0x100) } }
    pub const fn in_pop_ch(self, n: usize) -> Reg<InPopCh, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x518 + n * 0x100) } }
    pub const fn in_link_conf_ch(self, n: usize) -> Reg<InLinkConfCh, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x51c + n * 0x100) } }
    pub const fn in_link_addr_ch(self, n: usize) -> Reg<InLinkAddrCh, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x520 + n * 0x100) } }
    pub const fn in_state_ch(self, n: usize) -> Reg<InStateCh, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x524 + n * 0x100) } }
    pub const fn in_suc_eof_des_addr_ch(self, n: usize) -> Reg<InSucEofDesAddrCh, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x528 + n * 0x100) } }
    pub const fn in_err_eof_des_addr_ch(self, n: usize) -> Reg<InErrEofDesAddrCh, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x52c + n * 0x100) } }
    pub const fn in_dscr_ch(self, n: usize) -> Reg<InDscrCh, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x530 + n * 0x100) } }
    pub const fn in_dscr_bf_ch0(self, n: usize) -> Reg<InDscrBfCh0, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x534 + n * 0x4) } }
    pub const fn in_peri_sel_ch(self, n: usize) -> Reg<InPeriSelCh, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x53c + n * 0x100) } }
    pub const fn in_arb_ch(self, n: usize) -> Reg<InArbCh, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x540 + n * 0x100) } }
    pub const fn in_ro_status_ch(self, n: usize) -> Reg<InRoStatusCh, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x544 + n * 0x100) } }
    pub const fn in_ro_pd_conf_ch0(self) -> Reg<InRoPdConfCh0, RW> { unsafe { Reg::new(self.address + 0x548) } }
    pub const fn in_color_convert_ch0(self) -> Reg<InColorConvertCh0, RW> { unsafe { Reg::new(self.address + 0x54c) } }
    pub const fn in_scramble_ch0(self) -> Reg<InScrambleCh0, RW> { unsafe { Reg::new(self.address + 0x550) } }
    pub const fn in_color_param0_ch0(self) -> Reg<InColorParam0Ch0, RW> { unsafe { Reg::new(self.address + 0x554) } }
    pub const fn in_color_param1_ch0(self) -> Reg<InColorParam1Ch0, RW> { unsafe { Reg::new(self.address + 0x558) } }
    pub const fn in_color_param2_ch0(self) -> Reg<InColorParam2Ch0, RW> { unsafe { Reg::new(self.address + 0x55c) } }
    pub const fn in_color_param3_ch0(self) -> Reg<InColorParam3Ch0, RW> { unsafe { Reg::new(self.address + 0x560) } }
    pub const fn in_color_param4_ch0(self) -> Reg<InColorParam4Ch0, RW> { unsafe { Reg::new(self.address + 0x564) } }
    pub const fn in_color_param5_ch0(self) -> Reg<InColorParam5Ch0, RW> { unsafe { Reg::new(self.address + 0x568) } }
    pub const fn in_etm_conf_ch(self, n: usize) -> Reg<InEtmConfCh, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x56c + n * 0xdc) } }
    pub const fn in_dscr_bf_ch1(self, n: usize) -> Reg<InDscrBfCh1, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x634 + n * 0x4) } }
    pub const fn axi_err(self) -> Reg<AxiErr, R> { unsafe { Reg::new(self.address + 0xa00) } }
    pub const fn rst_conf(self) -> Reg<RstConf, RW> { unsafe { Reg::new(self.address + 0xa04) } }
    pub const fn intr_mem_start_addr(self) -> Reg<IntrMemStartAddr, RW> { unsafe { Reg::new(self.address + 0xa08) } }
    pub const fn intr_mem_end_addr(self) -> Reg<IntrMemEndAddr, RW> { unsafe { Reg::new(self.address + 0xa0c) } }
    pub const fn extr_mem_start_addr(self) -> Reg<ExtrMemStartAddr, RW> { unsafe { Reg::new(self.address + 0xa10) } }
    pub const fn extr_mem_end_addr(self) -> Reg<ExtrMemEndAddr, RW> { unsafe { Reg::new(self.address + 0xa14) } }
    pub const fn out_arb_config(self) -> Reg<OutArbConfig, RW> { unsafe { Reg::new(self.address + 0xa18) } }
    pub const fn in_arb_config(self) -> Reg<InArbConfig, RW> { unsafe { Reg::new(self.address + 0xa1c) } }
    pub const fn rdn_result(self) -> Reg<RdnResult, RW> { unsafe { Reg::new(self.address + 0xa20) } }
    pub const fn rdn_eco_high(self) -> Reg<RdnEcoHigh, RW> { unsafe { Reg::new(self.address + 0xa24) } }
    pub const fn rdn_eco_low(self) -> Reg<RdnEcoLow, RW> { unsafe { Reg::new(self.address + 0xa28) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0xa2c) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutConf0Ch(pub u32);

impl OutConf0Ch {
    pub const fn out_auto_wrback_ch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_out_auto_wrback_ch(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn out_eof_mode_ch(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_out_eof_mode_ch(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn outdscr_burst_en_ch(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_outdscr_burst_en_ch(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn out_ecc_aes_en_ch(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_out_ecc_aes_en_ch(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn out_check_owner_ch(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_out_check_owner_ch(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn out_loop_test_ch(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_out_loop_test_ch(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn out_mem_burst_length_ch(self) -> u32 { get(self.0, 6, 3) }
    pub const fn set_out_mem_burst_length_ch(&mut self, value: u32) { set(&mut self.0, 6, 3, value) }
    pub const fn out_macro_block_size_ch(self) -> u32 { get(self.0, 9, 2) }
    pub const fn set_out_macro_block_size_ch(&mut self, value: u32) { set(&mut self.0, 9, 2, value) }
    pub const fn out_dscr_port_en_ch(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_out_dscr_port_en_ch(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn out_page_bound_en_ch(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_out_page_bound_en_ch(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn out_reorder_en_ch(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_out_reorder_en_ch(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn out_rst_ch(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_out_rst_ch(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn out_cmd_disable_ch(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_out_cmd_disable_ch(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn out_arb_weight_opt_dis_ch(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_out_arb_weight_opt_dis_ch(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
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
    pub const fn outfifo_ovf_l1_ch_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_outfifo_ovf_l1_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn outfifo_udf_l1_ch_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_outfifo_udf_l1_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn outfifo_ovf_l2_ch_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_outfifo_ovf_l2_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn outfifo_udf_l2_ch_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_outfifo_udf_l2_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn outfifo_ovf_l3_ch_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_outfifo_ovf_l3_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn outfifo_udf_l3_ch_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_outfifo_udf_l3_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn outfifo_ro_ovf_ch_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_outfifo_ro_ovf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn outfifo_ro_udf_ch_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_outfifo_ro_udf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn out_dscr_task_ovf_ch_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_out_dscr_task_ovf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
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
    pub const fn outfifo_ovf_l1_ch_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_outfifo_ovf_l1_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn outfifo_udf_l1_ch_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_outfifo_udf_l1_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn outfifo_ovf_l2_ch_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_outfifo_ovf_l2_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn outfifo_udf_l2_ch_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_outfifo_udf_l2_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn outfifo_ovf_l3_ch_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_outfifo_ovf_l3_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn outfifo_udf_l3_ch_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_outfifo_udf_l3_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn outfifo_ro_ovf_ch_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_outfifo_ro_ovf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn outfifo_ro_udf_ch_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_outfifo_ro_udf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn out_dscr_task_ovf_ch_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_out_dscr_task_ovf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutIntStCh(pub u32);

impl OutIntStCh {
    pub const fn out_done_ch_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn out_eof_ch_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn out_dscr_err_ch_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn out_total_eof_ch_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn outfifo_ovf_l1_ch_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn outfifo_udf_l1_ch_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn outfifo_ovf_l2_ch_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn outfifo_udf_l2_ch_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn outfifo_ovf_l3_ch_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn outfifo_udf_l3_ch_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn outfifo_ro_ovf_ch_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn outfifo_ro_udf_ch_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn out_dscr_task_ovf_ch_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutIntClrCh(pub u32);

impl OutIntClrCh {
    pub const fn set_out_done_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_out_eof_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_out_dscr_err_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_out_total_eof_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_outfifo_ovf_l1_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_outfifo_udf_l1_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_outfifo_ovf_l2_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_outfifo_udf_l2_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_outfifo_ovf_l3_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_outfifo_udf_l3_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_outfifo_ro_ovf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_outfifo_ro_udf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_out_dscr_task_ovf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutfifoStatusCh(pub u32);

impl OutfifoStatusCh {
    pub const fn outfifo_full_l2_ch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn outfifo_empty_l2_ch(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn outfifo_cnt_l2_ch(self) -> u32 { get(self.0, 2, 4) }
    pub const fn out_remain_under_1b_ch(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn out_remain_under_2b_ch(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn out_remain_under_3b_ch(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn out_remain_under_4b_ch(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn out_remain_under_5b_ch(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn out_remain_under_6b_ch(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn out_remain_under_7b_ch(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn out_remain_under_8b_ch(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn outfifo_full_l1_ch(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn outfifo_empty_l1_ch(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn outfifo_cnt_l1_ch(self) -> u32 { get(self.0, 17, 5) }
    pub const fn outfifo_full_l3_ch(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn outfifo_empty_l3_ch(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn outfifo_cnt_l3_ch(self) -> u32 { get(self.0, 24, 5) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutPushCh(pub u32);

impl OutPushCh {
    pub const fn outfifo_wdata_ch(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_outfifo_wdata_ch(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
    pub const fn outfifo_push_ch(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_outfifo_push_ch(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutLinkConfCh(pub u32);

impl OutLinkConfCh {
    pub const fn outlink_stop_ch(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_outlink_stop_ch(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn outlink_start_ch(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_outlink_start_ch(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn outlink_restart_ch(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_outlink_restart_ch(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn outlink_park_ch(self) -> bool { get(self.0, 23, 1) != 0 }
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
pub struct OutStateCh(pub u32);

impl OutStateCh {
    pub const fn outlink_dscr_addr_ch(self) -> u32 { get(self.0, 0, 18) }
    pub const fn out_dscr_state_ch(self) -> u32 { get(self.0, 18, 2) }
    pub const fn out_state_ch(self) -> u32 { get(self.0, 20, 4) }
    pub const fn out_reset_avail_ch(self) -> bool { get(self.0, 24, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutEofDesAddrCh(pub u32);

impl OutEofDesAddrCh {
    pub const fn out_eof_des_addr_ch(self) -> u32 { get(self.0, 0, 32) }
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
pub struct OutPeriSelCh(pub u32);

impl OutPeriSelCh {
    pub const fn out_peri_sel_ch(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_out_peri_sel_ch(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutArbCh(pub u32);

impl OutArbCh {
    pub const fn out_arb_token_num_ch(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_out_arb_token_num_ch(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn out_arb_priority_ch(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_out_arb_priority_ch(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutRoStatusCh(pub u32);

impl OutRoStatusCh {
    pub const fn outfifo_ro_cnt_ch(self) -> u32 { get(self.0, 0, 6) }
    pub const fn out_ro_wr_state_ch(self) -> u32 { get(self.0, 6, 2) }
    pub const fn out_ro_rd_state_ch(self) -> u32 { get(self.0, 8, 2) }
    pub const fn out_pixel_byte_ch(self) -> u32 { get(self.0, 10, 4) }
    pub const fn out_burst_block_num_ch(self) -> u32 { get(self.0, 14, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutRoPdConfCh0(pub u32);

impl OutRoPdConfCh0 {
    pub const fn out_ro_ram_force_pd_ch0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_out_ro_ram_force_pd_ch0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn out_ro_ram_force_pu_ch0(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_out_ro_ram_force_pu_ch0(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn out_ro_ram_clk_fo_ch0(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_out_ro_ram_clk_fo_ch0(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutColorConvertCh(pub u32);

impl OutColorConvertCh {
    pub const fn out_color_output_sel_ch(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_out_color_output_sel_ch(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn out_color_3b_proc_en_ch(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_out_color_3b_proc_en_ch(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn out_color_input_sel_ch(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_out_color_input_sel_ch(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutScrambleCh(pub u32);

impl OutScrambleCh {
    pub const fn out_scramble_sel_pre_ch(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_out_scramble_sel_pre_ch(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutColorParam0Ch(pub u32);

impl OutColorParam0Ch {
    pub const fn out_color_param_h0_ch(self) -> u32 { get(self.0, 0, 21) }
    pub const fn set_out_color_param_h0_ch(&mut self, value: u32) { set(&mut self.0, 0, 21, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutColorParam1Ch(pub u32);

impl OutColorParam1Ch {
    pub const fn out_color_param_h1_ch(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_out_color_param_h1_ch(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutColorParam2Ch(pub u32);

impl OutColorParam2Ch {
    pub const fn out_color_param_m0_ch(self) -> u32 { get(self.0, 0, 21) }
    pub const fn set_out_color_param_m0_ch(&mut self, value: u32) { set(&mut self.0, 0, 21, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutColorParam3Ch(pub u32);

impl OutColorParam3Ch {
    pub const fn out_color_param_m1_ch(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_out_color_param_m1_ch(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutColorParam4Ch(pub u32);

impl OutColorParam4Ch {
    pub const fn out_color_param_l0_ch(self) -> u32 { get(self.0, 0, 21) }
    pub const fn set_out_color_param_l0_ch(&mut self, value: u32) { set(&mut self.0, 0, 21, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutColorParam5Ch(pub u32);

impl OutColorParam5Ch {
    pub const fn out_color_param_l1_ch(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_out_color_param_l1_ch(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutEtmConfCh(pub u32);

impl OutEtmConfCh {
    pub const fn out_etm_en_ch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_out_etm_en_ch(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn out_etm_loop_en_ch(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_out_etm_loop_en_ch(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn out_dscr_task_mak_ch(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_out_dscr_task_mak_ch(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutDscrPortBlkCh(pub u32);

impl OutDscrPortBlkCh {
    pub const fn out_dscr_port_blk_h_ch(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_out_dscr_port_blk_h_ch(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
    pub const fn out_dscr_port_blk_v_ch(self) -> u32 { get(self.0, 14, 14) }
    pub const fn set_out_dscr_port_blk_v_ch(&mut self, value: u32) { set(&mut self.0, 14, 14, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InConf0Ch(pub u32);

impl InConf0Ch {
    pub const fn in_mem_trans_en_ch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_in_mem_trans_en_ch(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn indscr_burst_en_ch(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_indscr_burst_en_ch(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn in_ecc_aes_en_ch(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_in_ecc_aes_en_ch(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn in_check_owner_ch(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_in_check_owner_ch(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn in_loop_test_ch(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_in_loop_test_ch(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn in_mem_burst_length_ch(self) -> u32 { get(self.0, 6, 3) }
    pub const fn set_in_mem_burst_length_ch(&mut self, value: u32) { set(&mut self.0, 6, 3, value) }
    pub const fn in_macro_block_size_ch(self) -> u32 { get(self.0, 9, 2) }
    pub const fn set_in_macro_block_size_ch(&mut self, value: u32) { set(&mut self.0, 9, 2, value) }
    pub const fn in_dscr_port_en_ch(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_in_dscr_port_en_ch(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn in_page_bound_en_ch(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_in_page_bound_en_ch(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn in_reorder_en_ch(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_in_reorder_en_ch(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn in_rst_ch(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_in_rst_ch(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn in_cmd_disable_ch(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_in_cmd_disable_ch(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn in_arb_weight_opt_dis_ch(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_in_arb_weight_opt_dis_ch(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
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
    pub const fn infifo_ovf_l1_ch_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_infifo_ovf_l1_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn infifo_udf_l1_ch_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_infifo_udf_l1_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn infifo_ovf_l2_ch_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_infifo_ovf_l2_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn infifo_udf_l2_ch_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_infifo_udf_l2_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn infifo_ovf_l3_ch_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_infifo_ovf_l3_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn infifo_udf_l3_ch_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_infifo_udf_l3_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn in_dscr_empty_ch_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_in_dscr_empty_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn infifo_ro_ovf_ch_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_infifo_ro_ovf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn infifo_ro_udf_ch_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_infifo_ro_udf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn in_dscr_task_ovf_ch_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_in_dscr_task_ovf_ch_int_raw(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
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
    pub const fn infifo_ovf_l1_ch_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_infifo_ovf_l1_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn infifo_udf_l1_ch_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_infifo_udf_l1_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn infifo_ovf_l2_ch_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_infifo_ovf_l2_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn infifo_udf_l2_ch_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_infifo_udf_l2_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn infifo_ovf_l3_ch_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_infifo_ovf_l3_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn infifo_udf_l3_ch_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_infifo_udf_l3_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn in_dscr_empty_ch_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_in_dscr_empty_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn infifo_ro_ovf_ch_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_infifo_ro_ovf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn infifo_ro_udf_ch_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_infifo_ro_udf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn in_dscr_task_ovf_ch_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_in_dscr_task_ovf_ch_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InIntStCh(pub u32);

impl InIntStCh {
    pub const fn in_done_ch_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn in_suc_eof_ch_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn in_err_eof_ch_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn in_dscr_err_ch_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn infifo_ovf_l1_ch_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn infifo_udf_l1_ch_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn infifo_ovf_l2_ch_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn infifo_udf_l2_ch_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn infifo_ovf_l3_ch_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn infifo_udf_l3_ch_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn in_dscr_empty_ch_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn infifo_ro_ovf_ch_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn infifo_ro_udf_ch_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn in_dscr_task_ovf_ch_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InIntClrCh(pub u32);

impl InIntClrCh {
    pub const fn set_in_done_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_in_suc_eof_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_in_err_eof_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_in_dscr_err_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_infifo_ovf_l1_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_infifo_udf_l1_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_infifo_ovf_l2_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_infifo_udf_l2_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_infifo_ovf_l3_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_infifo_udf_l3_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_in_dscr_empty_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_infifo_ro_ovf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_infifo_ro_udf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_in_dscr_task_ovf_ch_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InfifoStatusCh(pub u32);

impl InfifoStatusCh {
    pub const fn infifo_full_l2_ch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn infifo_empty_l2_ch(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn infifo_cnt_l2_ch(self) -> u32 { get(self.0, 2, 4) }
    pub const fn in_remain_under_1b_ch(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn in_remain_under_2b_ch(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn in_remain_under_3b_ch(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn in_remain_under_4b_ch(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn in_remain_under_5b_ch(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn in_remain_under_6b_ch(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn in_remain_under_7b_ch(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn in_remain_under_8b_ch(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn infifo_full_l1_ch(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn infifo_empty_l1_ch(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn infifo_cnt_l1_ch(self) -> u32 { get(self.0, 17, 5) }
    pub const fn infifo_full_l3_ch(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn infifo_empty_l3_ch(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn infifo_cnt_l3_ch(self) -> u32 { get(self.0, 24, 5) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InPopCh(pub u32);

impl InPopCh {
    pub const fn infifo_rdata_ch(self) -> u32 { get(self.0, 0, 11) }
    pub const fn infifo_pop_ch(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_infifo_pop_ch(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InLinkConfCh(pub u32);

impl InLinkConfCh {
    pub const fn inlink_auto_ret_ch(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_inlink_auto_ret_ch(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn inlink_stop_ch(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_inlink_stop_ch(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn inlink_start_ch(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_inlink_start_ch(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn inlink_restart_ch(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_inlink_restart_ch(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn inlink_park_ch(self) -> bool { get(self.0, 24, 1) != 0 }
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
pub struct InStateCh(pub u32);

impl InStateCh {
    pub const fn inlink_dscr_addr_ch(self) -> u32 { get(self.0, 0, 18) }
    pub const fn in_dscr_state_ch(self) -> u32 { get(self.0, 18, 2) }
    pub const fn in_state_ch(self) -> u32 { get(self.0, 20, 3) }
    pub const fn in_reset_avail_ch(self) -> bool { get(self.0, 23, 1) != 0 }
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
pub struct InDscrBfCh0(pub u32);

impl InDscrBfCh0 {
    pub const fn inlink_dscr_bf_ch0(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InPeriSelCh(pub u32);

impl InPeriSelCh {
    pub const fn in_peri_sel_ch(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_in_peri_sel_ch(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InArbCh(pub u32);

impl InArbCh {
    pub const fn in_arb_token_num_ch(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_in_arb_token_num_ch(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn in_arb_priority_ch(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_in_arb_priority_ch(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InRoStatusCh(pub u32);

impl InRoStatusCh {
    pub const fn infifo_ro_cnt_ch(self) -> u32 { get(self.0, 0, 5) }
    pub const fn in_ro_wr_state_ch(self) -> u32 { get(self.0, 5, 2) }
    pub const fn in_ro_rd_state_ch(self) -> u32 { get(self.0, 7, 2) }
    pub const fn in_pixel_byte_ch(self) -> u32 { get(self.0, 9, 4) }
    pub const fn in_burst_block_num_ch(self) -> u32 { get(self.0, 13, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InRoPdConfCh0(pub u32);

impl InRoPdConfCh0 {
    pub const fn in_ro_ram_force_pd_ch0(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_in_ro_ram_force_pd_ch0(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn in_ro_ram_force_pu_ch0(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_in_ro_ram_force_pu_ch0(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn in_ro_ram_clk_fo_ch0(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_in_ro_ram_clk_fo_ch0(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InColorConvertCh0(pub u32);

impl InColorConvertCh0 {
    pub const fn in_color_output_sel_ch0(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_in_color_output_sel_ch0(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn in_color_3b_proc_en_ch0(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_in_color_3b_proc_en_ch0(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn in_color_input_sel_ch0(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_in_color_input_sel_ch0(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InScrambleCh0(pub u32);

impl InScrambleCh0 {
    pub const fn in_scramble_sel_pre_ch0(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_in_scramble_sel_pre_ch0(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn in_scramble_sel_post_ch0(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_in_scramble_sel_post_ch0(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InColorParam0Ch0(pub u32);

impl InColorParam0Ch0 {
    pub const fn in_color_param_h0_ch0(self) -> u32 { get(self.0, 0, 21) }
    pub const fn set_in_color_param_h0_ch0(&mut self, value: u32) { set(&mut self.0, 0, 21, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InColorParam1Ch0(pub u32);

impl InColorParam1Ch0 {
    pub const fn in_color_param_h1_ch0(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_in_color_param_h1_ch0(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InColorParam2Ch0(pub u32);

impl InColorParam2Ch0 {
    pub const fn in_color_param_m0_ch0(self) -> u32 { get(self.0, 0, 21) }
    pub const fn set_in_color_param_m0_ch0(&mut self, value: u32) { set(&mut self.0, 0, 21, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InColorParam3Ch0(pub u32);

impl InColorParam3Ch0 {
    pub const fn in_color_param_m1_ch0(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_in_color_param_m1_ch0(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InColorParam4Ch0(pub u32);

impl InColorParam4Ch0 {
    pub const fn in_color_param_l0_ch0(self) -> u32 { get(self.0, 0, 21) }
    pub const fn set_in_color_param_l0_ch0(&mut self, value: u32) { set(&mut self.0, 0, 21, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InColorParam5Ch0(pub u32);

impl InColorParam5Ch0 {
    pub const fn in_color_param_l1_ch0(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_in_color_param_l1_ch0(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InEtmConfCh(pub u32);

impl InEtmConfCh {
    pub const fn in_etm_en_ch(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_in_etm_en_ch(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn in_etm_loop_en_ch(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_in_etm_loop_en_ch(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn in_dscr_task_mak_ch(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_in_dscr_task_mak_ch(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InDscrBfCh1(pub u32);

impl InDscrBfCh1 {
    pub const fn inlink_dscr_bf_ch1(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AxiErr(pub u32);

impl AxiErr {
    pub const fn rid_err_cnt(self) -> u32 { get(self.0, 0, 4) }
    pub const fn rresp_err_cnt(self) -> u32 { get(self.0, 4, 4) }
    pub const fn wresp_err_cnt(self) -> u32 { get(self.0, 8, 4) }
    pub const fn rd_fifo_cnt(self) -> u32 { get(self.0, 12, 3) }
    pub const fn rd_bak_fifo_cnt(self) -> u32 { get(self.0, 15, 4) }
    pub const fn wr_fifo_cnt(self) -> u32 { get(self.0, 19, 3) }
    pub const fn wr_bak_fifo_cnt(self) -> u32 { get(self.0, 22, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RstConf(pub u32);

impl RstConf {
    pub const fn axim_rd_rst(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_axim_rd_rst(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn axim_wr_rst(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_axim_wr_rst(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn clk_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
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
pub struct OutArbConfig(pub u32);

impl OutArbConfig {
    pub const fn out_arb_timeout_num(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_out_arb_timeout_num(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn out_weight_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_out_weight_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InArbConfig(pub u32);

impl InArbConfig {
    pub const fn in_arb_timeout_num(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_in_arb_timeout_num(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn in_weight_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_in_weight_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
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
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

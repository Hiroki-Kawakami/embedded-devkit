/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/sdio_slc_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct SdioSlc {
    address: usize,
}

impl SdioSlc {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn slcconf0(self) -> Reg<Slcconf0, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn slc0int_raw(self) -> Reg<Slc0intRaw, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn slc0int_st(self) -> Reg<Slc0intSt, R> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn slc0int_ena(self) -> Reg<Slc0intEna, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn slc0int_clr(self) -> Reg<Slc0intClr, W> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn slc1int_raw(self) -> Reg<Slc1intRaw, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn slc1int_st(self) -> Reg<Slc1intSt, R> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn slc1int_ena(self) -> Reg<Slc1intEna, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn slc1int_clr(self) -> Reg<Slc1intClr, W> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn slcrx_status(self) -> Reg<SlcrxStatus, R> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn slcrxfifo_push(self, n: usize) -> Reg<SlcrxfifoPush, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x28 + n * 0x4) } }
    pub const fn slctx_status(self) -> Reg<SlctxStatus, R> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn slctxfifo_pop(self, n: usize) -> Reg<SlctxfifoPop, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x34 + n * 0x4) } }
    pub const fn slc0rx_link(self) -> Reg<Slc0rxLink, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn slcrx_link_addr(self, n: usize) -> Reg<SlcrxLinkAddr, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x40 + n * 0x10) } }
    pub const fn slctx_link(self, n: usize) -> Reg<SlctxLink, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x44 + n * 0x10) } }
    pub const fn slctx_link_addr(self, n: usize) -> Reg<SlctxLinkAddr, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x48 + n * 0x10) } }
    pub const fn slc1rx_link(self) -> Reg<Slc1rxLink, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn slcintvec_tohost(self) -> Reg<SlcintvecTohost, W> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn slc0token(self, n: usize) -> Reg<Slc0token, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x60 + n * 0x4) } }
    pub const fn slc1token(self, n: usize) -> Reg<Slc1token, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x68 + n * 0x4) } }
    pub const fn slcconf1(self) -> Reg<Slcconf1, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn slc0_state(self, n: usize) -> Reg<Slc0State, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x74 + n * 0x4) } }
    pub const fn slc1_state(self, n: usize) -> Reg<Slc1State, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x7c + n * 0x4) } }
    pub const fn slcbridge_conf(self) -> Reg<SlcbridgeConf, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn slc_to_eof_des_addr(self, n: usize) -> Reg<SlcToEofDesAddr, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x88 + n * 0xc) } }
    pub const fn slc_tx_eof_des_addr(self, n: usize) -> Reg<SlcTxEofDesAddr, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x8c + n * 0xc) } }
    pub const fn slc_to_eof_bfr_des_addr(self, n: usize) -> Reg<SlcToEofBfrDesAddr, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x90 + n * 0xc) } }
    pub const fn slc_ahb_test(self) -> Reg<SlcAhbTest, RW> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn slc_sdio_st(self) -> Reg<SlcSdioSt, R> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn slc_rx_dscr_conf(self) -> Reg<SlcRxDscrConf, RW> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn slc_txlink_dscr(self, n: usize) -> Reg<SlcTxlinkDscr, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0xac + n * 0x18) } }
    pub const fn slc0_txlink_dscr_bf(self, n: usize) -> Reg<Slc0TxlinkDscrBf, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0xb0 + n * 0x4) } }
    pub const fn slc_rxlink_dscr(self, n: usize) -> Reg<SlcRxlinkDscr, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0xb8 + n * 0x18) } }
    pub const fn slc0_rxlink_dscr_bf(self, n: usize) -> Reg<Slc0RxlinkDscrBf, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0xbc + n * 0x4) } }
    pub const fn slc1_txlink_dscr_bf(self, n: usize) -> Reg<Slc1TxlinkDscrBf, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0xc8 + n * 0x4) } }
    pub const fn slc1_rxlink_dscr_bf(self, n: usize) -> Reg<Slc1RxlinkDscrBf, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0xd4 + n * 0x4) } }
    pub const fn slc_tx_erreof_des_addr(self, n: usize) -> Reg<SlcTxErreofDesAddr, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0xdc + n * 0x4) } }
    pub const fn slc_token_lat(self) -> Reg<SlcTokenLat, R> { unsafe { Reg::new(self.address + 0xe4) } }
    pub const fn slc_tx_dscr_conf(self) -> Reg<SlcTxDscrConf, RW> { unsafe { Reg::new(self.address + 0xe8) } }
    pub const fn slc_cmd_infor(self, n: usize) -> Reg<SlcCmdInfor, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0xec + n * 0x4) } }
    pub const fn slc0_len_conf(self) -> Reg<Slc0LenConf, RW> { unsafe { Reg::new(self.address + 0xf4) } }
    pub const fn slc0_length(self) -> Reg<Slc0Length, R> { unsafe { Reg::new(self.address + 0xf8) } }
    pub const fn slc0_txpkt_h_dscr(self) -> Reg<Slc0TxpktHDscr, RW> { unsafe { Reg::new(self.address + 0xfc) } }
    pub const fn slc0_txpkt_e_dscr(self) -> Reg<Slc0TxpktEDscr, RW> { unsafe { Reg::new(self.address + 0x100) } }
    pub const fn slc0_rxpkt_h_dscr(self) -> Reg<Slc0RxpktHDscr, RW> { unsafe { Reg::new(self.address + 0x104) } }
    pub const fn slc0_rxpkt_e_dscr(self) -> Reg<Slc0RxpktEDscr, RW> { unsafe { Reg::new(self.address + 0x108) } }
    pub const fn slc0_txpktu_h_dscr(self) -> Reg<Slc0TxpktuHDscr, R> { unsafe { Reg::new(self.address + 0x10c) } }
    pub const fn slc0_txpktu_e_dscr(self) -> Reg<Slc0TxpktuEDscr, R> { unsafe { Reg::new(self.address + 0x110) } }
    pub const fn slc0_rxpktu_h_dscr(self) -> Reg<Slc0RxpktuHDscr, R> { unsafe { Reg::new(self.address + 0x114) } }
    pub const fn slc0_rxpktu_e_dscr(self) -> Reg<Slc0RxpktuEDscr, R> { unsafe { Reg::new(self.address + 0x118) } }
    pub const fn slc_seq_position(self) -> Reg<SlcSeqPosition, RW> { unsafe { Reg::new(self.address + 0x11c) } }
    pub const fn slc0_dscr_rec_conf(self) -> Reg<Slc0DscrRecConf, RW> { unsafe { Reg::new(self.address + 0x120) } }
    pub const fn slc_sdio_crc_st0(self) -> Reg<SlcSdioCrcSt0, R> { unsafe { Reg::new(self.address + 0x124) } }
    pub const fn slc_sdio_crc_st1(self) -> Reg<SlcSdioCrcSt1, RW> { unsafe { Reg::new(self.address + 0x128) } }
    pub const fn slc0_eof_start_des(self) -> Reg<Slc0EofStartDes, R> { unsafe { Reg::new(self.address + 0x12c) } }
    pub const fn slc0_push_dscr_addr(self) -> Reg<Slc0PushDscrAddr, R> { unsafe { Reg::new(self.address + 0x130) } }
    pub const fn slc0_done_dscr_addr(self) -> Reg<Slc0DoneDscrAddr, R> { unsafe { Reg::new(self.address + 0x134) } }
    pub const fn slc0_sub_start_des(self) -> Reg<Slc0SubStartDes, R> { unsafe { Reg::new(self.address + 0x138) } }
    pub const fn slc0_dscr_cnt(self) -> Reg<Slc0DscrCnt, R> { unsafe { Reg::new(self.address + 0x13c) } }
    pub const fn slc0_len_lim_conf(self) -> Reg<Slc0LenLimConf, RW> { unsafe { Reg::new(self.address + 0x140) } }
    pub const fn slc0int_st1(self) -> Reg<Slc0intSt1, R> { unsafe { Reg::new(self.address + 0x144) } }
    pub const fn slc0int_ena1(self) -> Reg<Slc0intEna1, RW> { unsafe { Reg::new(self.address + 0x148) } }
    pub const fn slc1int_st1(self) -> Reg<Slc1intSt1, R> { unsafe { Reg::new(self.address + 0x14c) } }
    pub const fn slc1int_ena1(self) -> Reg<Slc1intEna1, RW> { unsafe { Reg::new(self.address + 0x150) } }
    pub const fn slc_tx_sharemem_start(self, n: usize) -> Reg<SlcTxSharememStart, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x154 + n * 0x10) } }
    pub const fn slc_tx_sharemem_end(self, n: usize) -> Reg<SlcTxSharememEnd, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x158 + n * 0x10) } }
    pub const fn slc_rx_sharemem_start(self, n: usize) -> Reg<SlcRxSharememStart, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x15c + n * 0x10) } }
    pub const fn slc_rx_sharemem_end(self, n: usize) -> Reg<SlcRxSharememEnd, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x160 + n * 0x10) } }
    pub const fn hda_tx_sharemem_start(self) -> Reg<HdaTxSharememStart, RW> { unsafe { Reg::new(self.address + 0x174) } }
    pub const fn hda_rx_sharemem_start(self) -> Reg<HdaRxSharememStart, RW> { unsafe { Reg::new(self.address + 0x178) } }
    pub const fn slc_burst_len(self) -> Reg<SlcBurstLen, RW> { unsafe { Reg::new(self.address + 0x17c) } }
    pub const fn slcdate(self) -> Reg<Slcdate, RW> { unsafe { Reg::new(self.address + 0x1f8) } }
    pub const fn slcid(self) -> Reg<Slcid, RW> { unsafe { Reg::new(self.address + 0x1fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slcconf0(pub u32);

impl Slcconf0 {
    pub const fn slc0_tx_rst(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slc0_tx_rst(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn slc0_rx_rst(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_slc0_rx_rst(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn slc_ahbm_fifo_rst(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_slc_ahbm_fifo_rst(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn slc_ahbm_rst(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slc_ahbm_rst(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn slc0_tx_loop_test(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_slc0_tx_loop_test(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn slc0_rx_loop_test(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_slc0_rx_loop_test(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn slc0_rx_auto_wrback(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_slc0_rx_auto_wrback(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn slc0_rx_no_restart_clr(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_slc0_rx_no_restart_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn slc0_rxdscr_burst_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_slc0_rxdscr_burst_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn slc0_rxdata_burst_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_slc0_rxdata_burst_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn slc0_rxlink_auto_ret(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_slc0_rxlink_auto_ret(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn slc0_txlink_auto_ret(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_slc0_txlink_auto_ret(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn slc0_txdscr_burst_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_slc0_txdscr_burst_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn slc0_txdata_burst_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_slc0_txdata_burst_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn slc0_token_auto_clr(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_slc0_token_auto_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn slc0_token_sel(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_slc0_token_sel(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn slc1_tx_rst(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slc1_tx_rst(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn slc1_rx_rst(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_slc1_rx_rst(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn slc0_wr_retry_mask_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_slc0_wr_retry_mask_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn slc1_wr_retry_mask_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_slc1_wr_retry_mask_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn slc1_tx_loop_test(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_slc1_tx_loop_test(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn slc1_rx_loop_test(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_slc1_rx_loop_test(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn slc1_rx_auto_wrback(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_slc1_rx_auto_wrback(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn slc1_rx_no_restart_clr(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_slc1_rx_no_restart_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn slc1_rxdscr_burst_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_slc1_rxdscr_burst_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn slc1_rxdata_burst_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_slc1_rxdata_burst_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn slc1_rxlink_auto_ret(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_slc1_rxlink_auto_ret(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn slc1_txlink_auto_ret(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_slc1_txlink_auto_ret(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn slc1_txdscr_burst_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_slc1_txdscr_burst_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn slc1_txdata_burst_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_slc1_txdata_burst_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn slc1_token_auto_clr(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_slc1_token_auto_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn slc1_token_sel(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_slc1_token_sel(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0intRaw(pub u32);

impl Slc0intRaw {
    pub const fn slc_frhost_bit0_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slc_frhost_bit0_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn slc_frhost_bit1_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_slc_frhost_bit1_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn slc_frhost_bit2_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_slc_frhost_bit2_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn slc_frhost_bit3_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slc_frhost_bit3_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn slc_frhost_bit4_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_slc_frhost_bit4_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn slc_frhost_bit5_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_slc_frhost_bit5_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn slc_frhost_bit6_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_slc_frhost_bit6_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn slc_frhost_bit7_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_slc_frhost_bit7_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn slc0_rx_start_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_slc0_rx_start_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn slc0_tx_start_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_slc0_tx_start_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn slc0_rx_udf_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_slc0_rx_udf_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn slc0_tx_ovf_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_slc0_tx_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn slc0_token0_1to0_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_slc0_token0_1to0_int_raw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn slc0_token1_1to0_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_slc0_token1_1to0_int_raw(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn slc0_tx_done_int_raw(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_slc0_tx_done_int_raw(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn slc0_tx_suc_eof_int_raw(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_slc0_tx_suc_eof_int_raw(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn slc0_rx_done_int_raw(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slc0_rx_done_int_raw(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn slc0_rx_eof_int_raw(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_slc0_rx_eof_int_raw(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn slc0_tohost_int_raw(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_slc0_tohost_int_raw(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn slc0_tx_dscr_err_int_raw(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_slc0_tx_dscr_err_int_raw(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn slc0_rx_dscr_err_int_raw(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_slc0_rx_dscr_err_int_raw(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn slc0_tx_dscr_empty_int_raw(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_slc0_tx_dscr_empty_int_raw(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn slc0_host_rd_ack_int_raw(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_slc0_host_rd_ack_int_raw(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn slc0_wr_retry_done_int_raw(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_slc0_wr_retry_done_int_raw(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn slc0_tx_err_eof_int_raw(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_slc0_tx_err_eof_int_raw(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn cmd_dtc_int_raw(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_cmd_dtc_int_raw(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn slc0_rx_quick_eof_int_raw(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_slc0_rx_quick_eof_int_raw(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn slc0_host_pop_eof_err_int_raw(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_slc0_host_pop_eof_err_int_raw(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn hda_recv_done_int_raw(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_hda_recv_done_int_raw(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0intSt(pub u32);

impl Slc0intSt {
    pub const fn slc_frhost_bit0_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn slc_frhost_bit1_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn slc_frhost_bit2_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn slc_frhost_bit3_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn slc_frhost_bit4_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn slc_frhost_bit5_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn slc_frhost_bit6_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn slc_frhost_bit7_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn slc0_rx_start_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn slc0_tx_start_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn slc0_rx_udf_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn slc0_tx_ovf_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn slc0_token0_1to0_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn slc0_token1_1to0_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn slc0_tx_done_int_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn slc0_tx_suc_eof_int_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn slc0_rx_done_int_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn slc0_rx_eof_int_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn slc0_tohost_int_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn slc0_tx_dscr_err_int_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn slc0_rx_dscr_err_int_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn slc0_tx_dscr_empty_int_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn slc0_host_rd_ack_int_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn slc0_wr_retry_done_int_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn slc0_tx_err_eof_int_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn cmd_dtc_int_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn slc0_rx_quick_eof_int_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn slc0_host_pop_eof_err_int_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn hda_recv_done_int_st(self) -> bool { get(self.0, 28, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0intEna(pub u32);

impl Slc0intEna {
    pub const fn slc_frhost_bit0_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slc_frhost_bit0_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn slc_frhost_bit1_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_slc_frhost_bit1_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn slc_frhost_bit2_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_slc_frhost_bit2_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn slc_frhost_bit3_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slc_frhost_bit3_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn slc_frhost_bit4_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_slc_frhost_bit4_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn slc_frhost_bit5_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_slc_frhost_bit5_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn slc_frhost_bit6_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_slc_frhost_bit6_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn slc_frhost_bit7_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_slc_frhost_bit7_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn slc0_rx_start_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_slc0_rx_start_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn slc0_tx_start_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_slc0_tx_start_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn slc0_rx_udf_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_slc0_rx_udf_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn slc0_tx_ovf_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_slc0_tx_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn slc0_token0_1to0_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_slc0_token0_1to0_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn slc0_token1_1to0_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_slc0_token1_1to0_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn slc0_tx_done_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_slc0_tx_done_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn slc0_tx_suc_eof_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_slc0_tx_suc_eof_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn slc0_rx_done_int_ena(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slc0_rx_done_int_ena(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn slc0_rx_eof_int_ena(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_slc0_rx_eof_int_ena(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn slc0_tohost_int_ena(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_slc0_tohost_int_ena(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn slc0_tx_dscr_err_int_ena(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_slc0_tx_dscr_err_int_ena(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn slc0_rx_dscr_err_int_ena(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_slc0_rx_dscr_err_int_ena(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn slc0_tx_dscr_empty_int_ena(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_slc0_tx_dscr_empty_int_ena(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn slc0_host_rd_ack_int_ena(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_slc0_host_rd_ack_int_ena(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn slc0_wr_retry_done_int_ena(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_slc0_wr_retry_done_int_ena(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn slc0_tx_err_eof_int_ena(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_slc0_tx_err_eof_int_ena(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn cmd_dtc_int_ena(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_cmd_dtc_int_ena(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn slc0_rx_quick_eof_int_ena(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_slc0_rx_quick_eof_int_ena(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn slc0_host_pop_eof_err_int_ena(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_slc0_host_pop_eof_err_int_ena(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn hda_recv_done_int_ena(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_hda_recv_done_int_ena(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0intClr(pub u32);

impl Slc0intClr {
    pub const fn set_slc_frhost_bit0_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_slc_frhost_bit1_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_slc_frhost_bit2_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_slc_frhost_bit3_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_slc_frhost_bit4_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_slc_frhost_bit5_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_slc_frhost_bit6_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_slc_frhost_bit7_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_slc0_rx_start_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_slc0_tx_start_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_slc0_rx_udf_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_slc0_tx_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_slc0_token0_1to0_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_slc0_token1_1to0_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_slc0_tx_done_int_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_slc0_tx_suc_eof_int_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_slc0_rx_done_int_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_slc0_rx_eof_int_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_slc0_tohost_int_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_slc0_tx_dscr_err_int_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_slc0_rx_dscr_err_int_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_slc0_tx_dscr_empty_int_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_slc0_host_rd_ack_int_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_slc0_wr_retry_done_int_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_slc0_tx_err_eof_int_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_cmd_dtc_int_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_slc0_rx_quick_eof_int_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_slc0_host_pop_eof_err_int_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_hda_recv_done_int_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc1intRaw(pub u32);

impl Slc1intRaw {
    pub const fn slc_frhost_bit8_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slc_frhost_bit8_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn slc_frhost_bit9_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_slc_frhost_bit9_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn slc_frhost_bit10_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_slc_frhost_bit10_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn slc_frhost_bit11_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slc_frhost_bit11_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn slc_frhost_bit12_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_slc_frhost_bit12_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn slc_frhost_bit13_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_slc_frhost_bit13_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn slc_frhost_bit14_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_slc_frhost_bit14_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn slc_frhost_bit15_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_slc_frhost_bit15_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn slc1_rx_start_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_slc1_rx_start_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn slc1_tx_start_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_slc1_tx_start_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn slc1_rx_udf_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_slc1_rx_udf_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn slc1_tx_ovf_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_slc1_tx_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn slc1_token0_1to0_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_slc1_token0_1to0_int_raw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn slc1_token1_1to0_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_slc1_token1_1to0_int_raw(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn slc1_tx_done_int_raw(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_slc1_tx_done_int_raw(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn slc1_tx_suc_eof_int_raw(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_slc1_tx_suc_eof_int_raw(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn slc1_rx_done_int_raw(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slc1_rx_done_int_raw(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn slc1_rx_eof_int_raw(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_slc1_rx_eof_int_raw(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn slc1_tohost_int_raw(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_slc1_tohost_int_raw(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn slc1_tx_dscr_err_int_raw(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_slc1_tx_dscr_err_int_raw(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn slc1_rx_dscr_err_int_raw(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_slc1_rx_dscr_err_int_raw(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn slc1_tx_dscr_empty_int_raw(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_slc1_tx_dscr_empty_int_raw(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn slc1_host_rd_ack_int_raw(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_slc1_host_rd_ack_int_raw(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn slc1_wr_retry_done_int_raw(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_slc1_wr_retry_done_int_raw(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn slc1_tx_err_eof_int_raw(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_slc1_tx_err_eof_int_raw(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc1intSt(pub u32);

impl Slc1intSt {
    pub const fn slc_frhost_bit8_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn slc_frhost_bit9_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn slc_frhost_bit10_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn slc_frhost_bit11_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn slc_frhost_bit12_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn slc_frhost_bit13_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn slc_frhost_bit14_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn slc_frhost_bit15_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn slc1_rx_start_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn slc1_tx_start_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn slc1_rx_udf_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn slc1_tx_ovf_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn slc1_token0_1to0_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn slc1_token1_1to0_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn slc1_tx_done_int_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn slc1_tx_suc_eof_int_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn slc1_rx_done_int_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn slc1_rx_eof_int_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn slc1_tohost_int_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn slc1_tx_dscr_err_int_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn slc1_rx_dscr_err_int_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn slc1_tx_dscr_empty_int_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn slc1_host_rd_ack_int_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn slc1_wr_retry_done_int_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn slc1_tx_err_eof_int_st(self) -> bool { get(self.0, 24, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc1intEna(pub u32);

impl Slc1intEna {
    pub const fn slc_frhost_bit8_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slc_frhost_bit8_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn slc_frhost_bit9_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_slc_frhost_bit9_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn slc_frhost_bit10_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_slc_frhost_bit10_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn slc_frhost_bit11_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slc_frhost_bit11_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn slc_frhost_bit12_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_slc_frhost_bit12_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn slc_frhost_bit13_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_slc_frhost_bit13_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn slc_frhost_bit14_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_slc_frhost_bit14_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn slc_frhost_bit15_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_slc_frhost_bit15_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn slc1_rx_start_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_slc1_rx_start_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn slc1_tx_start_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_slc1_tx_start_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn slc1_rx_udf_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_slc1_rx_udf_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn slc1_tx_ovf_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_slc1_tx_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn slc1_token0_1to0_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_slc1_token0_1to0_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn slc1_token1_1to0_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_slc1_token1_1to0_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn slc1_tx_done_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_slc1_tx_done_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn slc1_tx_suc_eof_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_slc1_tx_suc_eof_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn slc1_rx_done_int_ena(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slc1_rx_done_int_ena(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn slc1_rx_eof_int_ena(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_slc1_rx_eof_int_ena(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn slc1_tohost_int_ena(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_slc1_tohost_int_ena(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn slc1_tx_dscr_err_int_ena(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_slc1_tx_dscr_err_int_ena(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn slc1_rx_dscr_err_int_ena(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_slc1_rx_dscr_err_int_ena(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn slc1_tx_dscr_empty_int_ena(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_slc1_tx_dscr_empty_int_ena(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn slc1_host_rd_ack_int_ena(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_slc1_host_rd_ack_int_ena(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn slc1_wr_retry_done_int_ena(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_slc1_wr_retry_done_int_ena(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn slc1_tx_err_eof_int_ena(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_slc1_tx_err_eof_int_ena(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc1intClr(pub u32);

impl Slc1intClr {
    pub const fn set_slc_frhost_bit8_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_slc_frhost_bit9_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_slc_frhost_bit10_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_slc_frhost_bit11_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_slc_frhost_bit12_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_slc_frhost_bit13_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_slc_frhost_bit14_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_slc_frhost_bit15_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_slc1_rx_start_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_slc1_tx_start_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_slc1_rx_udf_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_slc1_tx_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_slc1_token0_1to0_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_slc1_token1_1to0_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_slc1_tx_done_int_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_slc1_tx_suc_eof_int_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_slc1_rx_done_int_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_slc1_rx_eof_int_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_slc1_tohost_int_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_slc1_tx_dscr_err_int_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_slc1_rx_dscr_err_int_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_slc1_tx_dscr_empty_int_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_slc1_host_rd_ack_int_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_slc1_wr_retry_done_int_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_slc1_tx_err_eof_int_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcrxStatus(pub u32);

impl SlcrxStatus {
    pub const fn slc0_rx_full(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn slc0_rx_empty(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn slc0_rx_buf_len(self) -> u32 { get(self.0, 2, 14) }
    pub const fn slc1_rx_full(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn slc1_rx_empty(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn slc1_rx_buf_len(self) -> u32 { get(self.0, 18, 14) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcrxfifoPush(pub u32);

impl SlcrxfifoPush {
    pub const fn slc_rxfifo_wdata(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_slc_rxfifo_wdata(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn slc_rxfifo_push(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slc_rxfifo_push(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlctxStatus(pub u32);

impl SlctxStatus {
    pub const fn slc0_tx_full(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn slc0_tx_empty(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn slc1_tx_full(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn slc1_tx_empty(self) -> bool { get(self.0, 17, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlctxfifoPop(pub u32);

impl SlctxfifoPop {
    pub const fn slc_txfifo_rdata(self) -> u32 { get(self.0, 0, 11) }
    pub const fn slc_txfifo_pop(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slc_txfifo_pop(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0rxLink(pub u32);

impl Slc0rxLink {
    pub const fn slc0_rxlink_stop(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_slc0_rxlink_stop(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn slc0_rxlink_start(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_slc0_rxlink_start(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn slc0_rxlink_restart(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_slc0_rxlink_restart(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn slc0_rxlink_park(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcrxLinkAddr(pub u32);

impl SlcrxLinkAddr {
    pub const fn slc_rxlink_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_slc_rxlink_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlctxLink(pub u32);

impl SlctxLink {
    pub const fn slc_txlink_stop(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_slc_txlink_stop(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn slc_txlink_start(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_slc_txlink_start(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn slc_txlink_restart(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_slc_txlink_restart(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn slc_txlink_park(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlctxLinkAddr(pub u32);

impl SlctxLinkAddr {
    pub const fn slc_txlink_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_slc_txlink_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc1rxLink(pub u32);

impl Slc1rxLink {
    pub const fn slc1_bt_packet(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_slc1_bt_packet(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn slc1_rxlink_stop(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_slc1_rxlink_stop(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn slc1_rxlink_start(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_slc1_rxlink_start(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn slc1_rxlink_restart(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_slc1_rxlink_restart(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn slc1_rxlink_park(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcintvecTohost(pub u32);

impl SlcintvecTohost {
    pub const fn set_slc0_tohost_intvec(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn set_slc1_tohost_intvec(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0token(pub u32);

impl Slc0token {
    pub const fn set_slc0_token_wdata(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn set_slc0_token_wr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_slc0_token_inc(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_slc0_token_inc_more(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn slc0_token(self) -> u32 { get(self.0, 16, 12) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc1token(pub u32);

impl Slc1token {
    pub const fn set_slc1_token_wdata(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn set_slc1_token_wr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_slc1_token_inc(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_slc1_token_inc_more(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn slc1_token(self) -> u32 { get(self.0, 16, 12) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slcconf1(pub u32);

impl Slcconf1 {
    pub const fn slc0_check_owner(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slc0_check_owner(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn slc0_tx_check_sum_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_slc0_tx_check_sum_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn slc0_rx_check_sum_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_slc0_rx_check_sum_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sdio_cmd_hold_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sdio_cmd_hold_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn slc0_len_auto_clr(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_slc0_len_auto_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn slc0_tx_stitch_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_slc0_tx_stitch_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn slc0_rx_stitch_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_slc0_rx_stitch_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn slc1_check_owner(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slc1_check_owner(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn slc1_tx_check_sum_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_slc1_tx_check_sum_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn slc1_rx_check_sum_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_slc1_rx_check_sum_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn host_int_level_sel(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_host_int_level_sel(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn slc1_tx_stitch_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_slc1_tx_stitch_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn slc1_rx_stitch_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_slc1_rx_stitch_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn sdio_clk_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_sdio_clk_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0State(pub u32);

impl Slc0State {
    pub const fn slc0_state(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc1State(pub u32);

impl Slc1State {
    pub const fn slc1_state(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcbridgeConf(pub u32);

impl SlcbridgeConf {
    pub const fn slc_txeof_ena(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_slc_txeof_ena(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn slc_fifo_map_ena(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_slc_fifo_map_ena(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn slc0_tx_dummy_mode(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_slc0_tx_dummy_mode(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn slc_hda_map_128k(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_slc_hda_map_128k(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn slc1_tx_dummy_mode(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_slc1_tx_dummy_mode(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn slc_tx_push_idle_num(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_slc_tx_push_idle_num(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcToEofDesAddr(pub u32);

impl SlcToEofDesAddr {
    pub const fn slc_to_eof_des_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcTxEofDesAddr(pub u32);

impl SlcTxEofDesAddr {
    pub const fn slc_tx_suc_eof_des_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcToEofBfrDesAddr(pub u32);

impl SlcToEofBfrDesAddr {
    pub const fn slc_to_eof_bfr_des_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcAhbTest(pub u32);

impl SlcAhbTest {
    pub const fn slc_ahb_testmode(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_slc_ahb_testmode(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn slc_ahb_testaddr(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_slc_ahb_testaddr(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcSdioSt(pub u32);

impl SlcSdioSt {
    pub const fn cmd_st(self) -> u32 { get(self.0, 0, 3) }
    pub const fn func_st(self) -> u32 { get(self.0, 4, 4) }
    pub const fn sdio_wakeup(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn bus_st(self) -> u32 { get(self.0, 12, 3) }
    pub const fn func1_acc_state(self) -> u32 { get(self.0, 16, 5) }
    pub const fn func2_acc_state(self) -> u32 { get(self.0, 24, 5) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcRxDscrConf(pub u32);

impl SlcRxDscrConf {
    pub const fn slc0_token_no_replace(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slc0_token_no_replace(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn slc0_infor_no_replace(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_slc0_infor_no_replace(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn slc0_rx_fill_mode(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_slc0_rx_fill_mode(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn slc0_rx_eof_mode(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slc0_rx_eof_mode(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn slc0_rx_fill_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_slc0_rx_fill_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn slc0_rd_retry_threshold(self) -> u32 { get(self.0, 5, 11) }
    pub const fn set_slc0_rd_retry_threshold(&mut self, value: u32) { set(&mut self.0, 5, 11, value) }
    pub const fn slc1_token_no_replace(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slc1_token_no_replace(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn slc1_infor_no_replace(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_slc1_infor_no_replace(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn slc1_rx_fill_mode(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_slc1_rx_fill_mode(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn slc1_rx_eof_mode(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_slc1_rx_eof_mode(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn slc1_rx_fill_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_slc1_rx_fill_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn slc1_rd_retry_threshold(self) -> u32 { get(self.0, 21, 11) }
    pub const fn set_slc1_rd_retry_threshold(&mut self, value: u32) { set(&mut self.0, 21, 11, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcTxlinkDscr(pub u32);

impl SlcTxlinkDscr {
    pub const fn slc_txlink_dscr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0TxlinkDscrBf(pub u32);

impl Slc0TxlinkDscrBf {
    pub const fn slc0_txlink_dscr_bf(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcRxlinkDscr(pub u32);

impl SlcRxlinkDscr {
    pub const fn slc_rxlink_dscr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0RxlinkDscrBf(pub u32);

impl Slc0RxlinkDscrBf {
    pub const fn slc0_rxlink_dscr_bf(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc1TxlinkDscrBf(pub u32);

impl Slc1TxlinkDscrBf {
    pub const fn slc1_txlink_dscr_bf(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc1RxlinkDscrBf(pub u32);

impl Slc1RxlinkDscrBf {
    pub const fn slc1_rxlink_dscr_bf(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcTxErreofDesAddr(pub u32);

impl SlcTxErreofDesAddr {
    pub const fn slc_tx_err_eof_des_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcTokenLat(pub u32);

impl SlcTokenLat {
    pub const fn slc0_token(self) -> u32 { get(self.0, 0, 12) }
    pub const fn slc1_token(self) -> u32 { get(self.0, 16, 12) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcTxDscrConf(pub u32);

impl SlcTxDscrConf {
    pub const fn slc_wr_retry_threshold(self) -> u32 { get(self.0, 0, 11) }
    pub const fn set_slc_wr_retry_threshold(&mut self, value: u32) { set(&mut self.0, 0, 11, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcCmdInfor(pub u32);

impl SlcCmdInfor {
    pub const fn cmd_content(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0LenConf(pub u32);

impl Slc0LenConf {
    pub const fn set_slc0_len_wdata(&mut self, value: u32) { set(&mut self.0, 0, 20, value) }
    pub const fn set_slc0_len_wr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_slc0_len_inc(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_slc0_len_inc_more(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_slc0_rx_packet_load_en(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_slc0_tx_packet_load_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_slc0_rx_get_used_dscr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_slc0_tx_get_used_dscr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn slc0_rx_new_pkt_ind(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn slc0_tx_new_pkt_ind(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn slc0_rx_packet_load_en_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_slc0_rx_packet_load_en_st(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn slc0_tx_packet_load_en_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_slc0_tx_packet_load_en_st(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0Length(pub u32);

impl Slc0Length {
    pub const fn slc0_len(self) -> u32 { get(self.0, 0, 20) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0TxpktHDscr(pub u32);

impl Slc0TxpktHDscr {
    pub const fn slc0_tx_pkt_h_dscr_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_slc0_tx_pkt_h_dscr_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0TxpktEDscr(pub u32);

impl Slc0TxpktEDscr {
    pub const fn slc0_tx_pkt_e_dscr_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_slc0_tx_pkt_e_dscr_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0RxpktHDscr(pub u32);

impl Slc0RxpktHDscr {
    pub const fn slc0_rx_pkt_h_dscr_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_slc0_rx_pkt_h_dscr_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0RxpktEDscr(pub u32);

impl Slc0RxpktEDscr {
    pub const fn slc0_rx_pkt_e_dscr_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_slc0_rx_pkt_e_dscr_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0TxpktuHDscr(pub u32);

impl Slc0TxpktuHDscr {
    pub const fn slc0_tx_pkt_start_dscr_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0TxpktuEDscr(pub u32);

impl Slc0TxpktuEDscr {
    pub const fn slc0_tx_pkt_end_dscr_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0RxpktuHDscr(pub u32);

impl Slc0RxpktuHDscr {
    pub const fn slc0_rx_pkt_start_dscr_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0RxpktuEDscr(pub u32);

impl Slc0RxpktuEDscr {
    pub const fn slc0_rx_pkt_end_dscr_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcSeqPosition(pub u32);

impl SlcSeqPosition {
    pub const fn slc0_seq_position(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_slc0_seq_position(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn slc1_seq_position(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_slc1_seq_position(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0DscrRecConf(pub u32);

impl Slc0DscrRecConf {
    pub const fn slc0_rx_dscr_rec_lim(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_slc0_rx_dscr_rec_lim(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcSdioCrcSt0(pub u32);

impl SlcSdioCrcSt0 {
    pub const fn dat0_crc_err_cnt(self) -> u32 { get(self.0, 0, 8) }
    pub const fn dat1_crc_err_cnt(self) -> u32 { get(self.0, 8, 8) }
    pub const fn dat2_crc_err_cnt(self) -> u32 { get(self.0, 16, 8) }
    pub const fn dat3_crc_err_cnt(self) -> u32 { get(self.0, 24, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcSdioCrcSt1(pub u32);

impl SlcSdioCrcSt1 {
    pub const fn cmd_crc_err_cnt(self) -> u32 { get(self.0, 0, 8) }
    pub const fn err_cnt_clr(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_err_cnt_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0EofStartDes(pub u32);

impl Slc0EofStartDes {
    pub const fn slc0_eof_start_des_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0PushDscrAddr(pub u32);

impl Slc0PushDscrAddr {
    pub const fn slc0_rx_push_dscr_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0DoneDscrAddr(pub u32);

impl Slc0DoneDscrAddr {
    pub const fn slc0_rx_done_dscr_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0SubStartDes(pub u32);

impl Slc0SubStartDes {
    pub const fn slc0_sub_pac_start_dscr_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0DscrCnt(pub u32);

impl Slc0DscrCnt {
    pub const fn slc0_rx_dscr_cnt_lat(self) -> u32 { get(self.0, 0, 10) }
    pub const fn slc0_rx_get_eof_occ(self) -> bool { get(self.0, 16, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0LenLimConf(pub u32);

impl Slc0LenLimConf {
    pub const fn slc0_len_lim(self) -> u32 { get(self.0, 0, 20) }
    pub const fn set_slc0_len_lim(&mut self, value: u32) { set(&mut self.0, 0, 20, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0intSt1(pub u32);

impl Slc0intSt1 {
    pub const fn slc_frhost_bit0_int_st1(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn slc_frhost_bit1_int_st1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn slc_frhost_bit2_int_st1(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn slc_frhost_bit3_int_st1(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn slc_frhost_bit4_int_st1(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn slc_frhost_bit5_int_st1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn slc_frhost_bit6_int_st1(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn slc_frhost_bit7_int_st1(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn slc0_rx_start_int_st1(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn slc0_tx_start_int_st1(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn slc0_rx_udf_int_st1(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn slc0_tx_ovf_int_st1(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn slc0_token0_1to0_int_st1(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn slc0_token1_1to0_int_st1(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn slc0_tx_done_int_st1(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn slc0_tx_suc_eof_int_st1(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn slc0_rx_done_int_st1(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn slc0_rx_eof_int_st1(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn slc0_tohost_int_st1(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn slc0_tx_dscr_err_int_st1(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn slc0_rx_dscr_err_int_st1(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn slc0_tx_dscr_empty_int_st1(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn slc0_host_rd_ack_int_st1(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn slc0_wr_retry_done_int_st1(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn slc0_tx_err_eof_int_st1(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn cmd_dtc_int_st1(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn slc0_rx_quick_eof_int_st1(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn slc0_host_pop_eof_err_int_st1(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn hda_recv_done_int_st1(self) -> bool { get(self.0, 28, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0intEna1(pub u32);

impl Slc0intEna1 {
    pub const fn slc_frhost_bit0_int_ena1(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slc_frhost_bit0_int_ena1(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn slc_frhost_bit1_int_ena1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_slc_frhost_bit1_int_ena1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn slc_frhost_bit2_int_ena1(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_slc_frhost_bit2_int_ena1(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn slc_frhost_bit3_int_ena1(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slc_frhost_bit3_int_ena1(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn slc_frhost_bit4_int_ena1(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_slc_frhost_bit4_int_ena1(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn slc_frhost_bit5_int_ena1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_slc_frhost_bit5_int_ena1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn slc_frhost_bit6_int_ena1(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_slc_frhost_bit6_int_ena1(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn slc_frhost_bit7_int_ena1(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_slc_frhost_bit7_int_ena1(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn slc0_rx_start_int_ena1(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_slc0_rx_start_int_ena1(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn slc0_tx_start_int_ena1(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_slc0_tx_start_int_ena1(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn slc0_rx_udf_int_ena1(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_slc0_rx_udf_int_ena1(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn slc0_tx_ovf_int_ena1(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_slc0_tx_ovf_int_ena1(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn slc0_token0_1to0_int_ena1(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_slc0_token0_1to0_int_ena1(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn slc0_token1_1to0_int_ena1(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_slc0_token1_1to0_int_ena1(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn slc0_tx_done_int_ena1(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_slc0_tx_done_int_ena1(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn slc0_tx_suc_eof_int_ena1(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_slc0_tx_suc_eof_int_ena1(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn slc0_rx_done_int_ena1(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slc0_rx_done_int_ena1(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn slc0_rx_eof_int_ena1(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_slc0_rx_eof_int_ena1(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn slc0_tohost_int_ena1(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_slc0_tohost_int_ena1(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn slc0_tx_dscr_err_int_ena1(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_slc0_tx_dscr_err_int_ena1(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn slc0_rx_dscr_err_int_ena1(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_slc0_rx_dscr_err_int_ena1(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn slc0_tx_dscr_empty_int_ena1(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_slc0_tx_dscr_empty_int_ena1(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn slc0_host_rd_ack_int_ena1(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_slc0_host_rd_ack_int_ena1(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn slc0_wr_retry_done_int_ena1(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_slc0_wr_retry_done_int_ena1(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn slc0_tx_err_eof_int_ena1(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_slc0_tx_err_eof_int_ena1(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn cmd_dtc_int_ena1(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_cmd_dtc_int_ena1(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn slc0_rx_quick_eof_int_ena1(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_slc0_rx_quick_eof_int_ena1(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn slc0_host_pop_eof_err_int_ena1(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_slc0_host_pop_eof_err_int_ena1(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn hda_recv_done_int_ena1(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_hda_recv_done_int_ena1(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc1intSt1(pub u32);

impl Slc1intSt1 {
    pub const fn slc_frhost_bit8_int_st1(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn slc_frhost_bit9_int_st1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn slc_frhost_bit10_int_st1(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn slc_frhost_bit11_int_st1(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn slc_frhost_bit12_int_st1(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn slc_frhost_bit13_int_st1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn slc_frhost_bit14_int_st1(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn slc_frhost_bit15_int_st1(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn slc1_rx_start_int_st1(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn slc1_tx_start_int_st1(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn slc1_rx_udf_int_st1(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn slc1_tx_ovf_int_st1(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn slc1_token0_1to0_int_st1(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn slc1_token1_1to0_int_st1(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn slc1_tx_done_int_st1(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn slc1_tx_suc_eof_int_st1(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn slc1_rx_done_int_st1(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn slc1_rx_eof_int_st1(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn slc1_tohost_int_st1(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn slc1_tx_dscr_err_int_st1(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn slc1_rx_dscr_err_int_st1(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn slc1_tx_dscr_empty_int_st1(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn slc1_host_rd_ack_int_st1(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn slc1_wr_retry_done_int_st1(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn slc1_tx_err_eof_int_st1(self) -> bool { get(self.0, 24, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc1intEna1(pub u32);

impl Slc1intEna1 {
    pub const fn slc_frhost_bit8_int_ena1(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slc_frhost_bit8_int_ena1(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn slc_frhost_bit9_int_ena1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_slc_frhost_bit9_int_ena1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn slc_frhost_bit10_int_ena1(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_slc_frhost_bit10_int_ena1(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn slc_frhost_bit11_int_ena1(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slc_frhost_bit11_int_ena1(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn slc_frhost_bit12_int_ena1(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_slc_frhost_bit12_int_ena1(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn slc_frhost_bit13_int_ena1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_slc_frhost_bit13_int_ena1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn slc_frhost_bit14_int_ena1(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_slc_frhost_bit14_int_ena1(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn slc_frhost_bit15_int_ena1(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_slc_frhost_bit15_int_ena1(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn slc1_rx_start_int_ena1(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_slc1_rx_start_int_ena1(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn slc1_tx_start_int_ena1(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_slc1_tx_start_int_ena1(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn slc1_rx_udf_int_ena1(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_slc1_rx_udf_int_ena1(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn slc1_tx_ovf_int_ena1(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_slc1_tx_ovf_int_ena1(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn slc1_token0_1to0_int_ena1(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_slc1_token0_1to0_int_ena1(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn slc1_token1_1to0_int_ena1(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_slc1_token1_1to0_int_ena1(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn slc1_tx_done_int_ena1(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_slc1_tx_done_int_ena1(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn slc1_tx_suc_eof_int_ena1(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_slc1_tx_suc_eof_int_ena1(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn slc1_rx_done_int_ena1(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slc1_rx_done_int_ena1(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn slc1_rx_eof_int_ena1(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_slc1_rx_eof_int_ena1(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn slc1_tohost_int_ena1(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_slc1_tohost_int_ena1(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn slc1_tx_dscr_err_int_ena1(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_slc1_tx_dscr_err_int_ena1(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn slc1_rx_dscr_err_int_ena1(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_slc1_rx_dscr_err_int_ena1(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn slc1_tx_dscr_empty_int_ena1(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_slc1_tx_dscr_empty_int_ena1(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn slc1_host_rd_ack_int_ena1(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_slc1_host_rd_ack_int_ena1(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn slc1_wr_retry_done_int_ena1(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_slc1_wr_retry_done_int_ena1(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn slc1_tx_err_eof_int_ena1(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_slc1_tx_err_eof_int_ena1(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcTxSharememStart(pub u32);

impl SlcTxSharememStart {
    pub const fn sdio_slc_tx_sharemem_start_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_sdio_slc_tx_sharemem_start_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcTxSharememEnd(pub u32);

impl SlcTxSharememEnd {
    pub const fn sdio_slc_tx_sharemem_end_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_sdio_slc_tx_sharemem_end_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcRxSharememStart(pub u32);

impl SlcRxSharememStart {
    pub const fn sdio_slc_rx_sharemem_start_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_sdio_slc_rx_sharemem_start_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcRxSharememEnd(pub u32);

impl SlcRxSharememEnd {
    pub const fn sdio_slc_rx_sharemem_end_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_sdio_slc_rx_sharemem_end_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HdaTxSharememStart(pub u32);

impl HdaTxSharememStart {
    pub const fn sdio_hda_tx_sharemem_start_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_sdio_hda_tx_sharemem_start_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HdaRxSharememStart(pub u32);

impl HdaRxSharememStart {
    pub const fn sdio_hda_rx_sharemem_start_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_sdio_hda_rx_sharemem_start_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcBurstLen(pub u32);

impl SlcBurstLen {
    pub const fn slc0_txdata_burst_len(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slc0_txdata_burst_len(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn slc0_rxdata_burst_len(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_slc0_rxdata_burst_len(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn slc1_txdata_burst_len(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_slc1_txdata_burst_len(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn slc1_rxdata_burst_len(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slc1_rxdata_burst_len(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slcdate(pub u32);

impl Slcdate {
    pub const fn slc_date(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_slc_date(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slcid(pub u32);

impl Slcid {
    pub const fn slc_id(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_slc_id(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

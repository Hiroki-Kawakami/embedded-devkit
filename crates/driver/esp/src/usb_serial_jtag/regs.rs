/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/usb_serial_jtag_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct UsbSerialJtag {
    address: usize,
}

impl UsbSerialJtag {
    pub const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn ep1(self) -> Reg<Ep1, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn ep1_conf(self) -> Reg<Ep1Conf, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn conf0(self) -> Reg<Conf0, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn test(self) -> Reg<Test, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn jfifo_st(self) -> Reg<JfifoSt, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn fram_num(self) -> Reg<FramNum, R> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn in_ep_st(self, n: usize) -> Reg<InEpSt, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x28 + n * 0x4) } }
    pub const fn out_ep0_st(self) -> Reg<OutEp0St, R> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn out_ep1_st(self) -> Reg<OutEp1St, R> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn out_ep2_st(self) -> Reg<OutEp2St, R> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn misc_conf(self) -> Reg<MiscConf, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn mem_conf(self) -> Reg<MemConf, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn chip_rst(self) -> Reg<ChipRst, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn set_line_code_w0(self) -> Reg<SetLineCodeW0, R> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn set_line_code_w1(self) -> Reg<SetLineCodeW1, R> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn get_line_code_w0(self) -> Reg<GetLineCodeW0, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn get_line_code_w1(self) -> Reg<GetLineCodeW1, RW> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn config_update(self) -> Reg<ConfigUpdate, W> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn ser_afifo_config(self) -> Reg<SerAfifoConfig, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn bus_reset_st(self) -> Reg<BusResetSt, R> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x80) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ep1(pub u32);

impl Ep1 {
    pub const fn rdwr_byte(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_rdwr_byte(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ep1Conf(pub u32);

impl Ep1Conf {
    pub const fn set_wr_done(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn serial_in_ep_data_free(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn serial_out_ep_data_avail(self) -> bool { get(self.0, 2, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn jtag_in_flush_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_jtag_in_flush_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn sof_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sof_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn serial_out_recv_pkt_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_serial_out_recv_pkt_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn serial_in_empty_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_serial_in_empty_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn pid_err_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_pid_err_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn crc5_err_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_crc5_err_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn crc16_err_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_crc16_err_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn stuff_err_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_stuff_err_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn in_token_rec_in_ep1_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_in_token_rec_in_ep1_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn usb_bus_reset_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_usb_bus_reset_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn out_ep1_zero_payload_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_out_ep1_zero_payload_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn out_ep2_zero_payload_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_out_ep2_zero_payload_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn rts_chg_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_rts_chg_int_raw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn dtr_chg_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_dtr_chg_int_raw(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn get_line_code_int_raw(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_get_line_code_int_raw(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_line_code_int_raw(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_set_line_code_int_raw(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn jtag_in_flush_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn sof_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn serial_out_recv_pkt_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn serial_in_empty_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn pid_err_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn crc5_err_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn crc16_err_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn stuff_err_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn in_token_rec_in_ep1_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn usb_bus_reset_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn out_ep1_zero_payload_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn out_ep2_zero_payload_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn rts_chg_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn dtr_chg_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn get_line_code_int_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_line_code_int_st(self) -> bool { get(self.0, 15, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn jtag_in_flush_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_jtag_in_flush_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn sof_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sof_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn serial_out_recv_pkt_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_serial_out_recv_pkt_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn serial_in_empty_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_serial_in_empty_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn pid_err_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_pid_err_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn crc5_err_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_crc5_err_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn crc16_err_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_crc16_err_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn stuff_err_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_stuff_err_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn in_token_rec_in_ep1_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_in_token_rec_in_ep1_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn usb_bus_reset_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_usb_bus_reset_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn out_ep1_zero_payload_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_out_ep1_zero_payload_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn out_ep2_zero_payload_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_out_ep2_zero_payload_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn rts_chg_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_rts_chg_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn dtr_chg_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_dtr_chg_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn get_line_code_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_get_line_code_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_line_code_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_set_line_code_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_jtag_in_flush_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_sof_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_serial_out_recv_pkt_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_serial_in_empty_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_pid_err_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_crc5_err_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_crc16_err_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_stuff_err_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_in_token_rec_in_ep1_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_usb_bus_reset_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_out_ep1_zero_payload_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_out_ep2_zero_payload_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_rts_chg_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_dtr_chg_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_get_line_code_int_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_set_line_code_int_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Conf0(pub u32);

impl Conf0 {
    pub const fn phy_sel(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_phy_sel(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn exchg_pins_override(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_exchg_pins_override(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn exchg_pins(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_exchg_pins(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn vrefh(self) -> u32 { get(self.0, 3, 2) }
    pub const fn set_vrefh(&mut self, value: u32) { set(&mut self.0, 3, 2, value) }
    pub const fn vrefl(self) -> u32 { get(self.0, 5, 2) }
    pub const fn set_vrefl(&mut self, value: u32) { set(&mut self.0, 5, 2, value) }
    pub const fn vref_override(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_vref_override(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn pad_pull_override(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_pad_pull_override(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn dp_pullup(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_dp_pullup(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn dp_pulldown(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_dp_pulldown(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn dm_pullup(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_dm_pullup(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn dm_pulldown(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_dm_pulldown(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn pullup_value(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_pullup_value(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn usb_pad_enable(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_usb_pad_enable(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn usb_jtag_bridge_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_usb_jtag_bridge_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Test(pub u32);

impl Test {
    pub const fn test_enable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_test_enable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn test_usb_oe(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_test_usb_oe(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn test_tx_dp(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_test_tx_dp(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn test_tx_dm(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_test_tx_dm(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn test_rx_rcv(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn test_rx_dp(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn test_rx_dm(self) -> bool { get(self.0, 6, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct JfifoSt(pub u32);

impl JfifoSt {
    pub const fn in_fifo_cnt(self) -> u32 { get(self.0, 0, 2) }
    pub const fn in_fifo_empty(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn in_fifo_full(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn out_fifo_cnt(self) -> u32 { get(self.0, 4, 2) }
    pub const fn out_fifo_empty(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn out_fifo_full(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn in_fifo_reset(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_in_fifo_reset(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn out_fifo_reset(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_out_fifo_reset(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FramNum(pub u32);

impl FramNum {
    pub const fn sof_frame_index(self) -> u32 { get(self.0, 0, 11) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InEpSt(pub u32);

impl InEpSt {
    pub const fn in_ep_state(self) -> u32 { get(self.0, 0, 2) }
    pub const fn in_ep_wr_addr(self) -> u32 { get(self.0, 2, 7) }
    pub const fn in_ep_rd_addr(self) -> u32 { get(self.0, 9, 7) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutEp0St(pub u32);

impl OutEp0St {
    pub const fn out_ep0_state(self) -> u32 { get(self.0, 0, 2) }
    pub const fn out_ep0_wr_addr(self) -> u32 { get(self.0, 2, 7) }
    pub const fn out_ep0_rd_addr(self) -> u32 { get(self.0, 9, 7) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutEp1St(pub u32);

impl OutEp1St {
    pub const fn out_ep1_state(self) -> u32 { get(self.0, 0, 2) }
    pub const fn out_ep1_wr_addr(self) -> u32 { get(self.0, 2, 7) }
    pub const fn out_ep1_rd_addr(self) -> u32 { get(self.0, 9, 7) }
    pub const fn out_ep1_rec_data_cnt(self) -> u32 { get(self.0, 16, 7) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutEp2St(pub u32);

impl OutEp2St {
    pub const fn out_ep2_state(self) -> u32 { get(self.0, 0, 2) }
    pub const fn out_ep2_wr_addr(self) -> u32 { get(self.0, 2, 7) }
    pub const fn out_ep2_rd_addr(self) -> u32 { get(self.0, 9, 7) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MiscConf(pub u32);

impl MiscConf {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MemConf(pub u32);

impl MemConf {
    pub const fn usb_mem_pd(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_usb_mem_pd(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn usb_mem_clk_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_usb_mem_clk_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChipRst(pub u32);

impl ChipRst {
    pub const fn rts(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn dtr(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn usb_uart_chip_rst_dis(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_usb_uart_chip_rst_dis(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetLineCodeW0(pub u32);

impl SetLineCodeW0 {
    pub const fn dw_dte_rate(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetLineCodeW1(pub u32);

impl SetLineCodeW1 {
    pub const fn bchar_format(self) -> u32 { get(self.0, 0, 8) }
    pub const fn bparity_type(self) -> u32 { get(self.0, 8, 8) }
    pub const fn bdata_bits(self) -> u32 { get(self.0, 16, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GetLineCodeW0(pub u32);

impl GetLineCodeW0 {
    pub const fn get_dw_dte_rate(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_get_dw_dte_rate(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GetLineCodeW1(pub u32);

impl GetLineCodeW1 {
    pub const fn get_bdata_bits(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_get_bdata_bits(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn get_bparity_type(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_get_bparity_type(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn get_bchar_format(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_get_bchar_format(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ConfigUpdate(pub u32);

impl ConfigUpdate {
    pub const fn set_config_update(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SerAfifoConfig(pub u32);

impl SerAfifoConfig {
    pub const fn serial_in_afifo_reset_wr(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_serial_in_afifo_reset_wr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn serial_in_afifo_reset_rd(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_serial_in_afifo_reset_rd(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn serial_out_afifo_reset_wr(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_serial_out_afifo_reset_wr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn serial_out_afifo_reset_rd(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_serial_out_afifo_reset_rd(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn serial_out_afifo_rempty(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn serial_in_afifo_wfull(self) -> bool { get(self.0, 5, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BusResetSt(pub u32);

impl BusResetSt {
    pub const fn usb_bus_reset_st(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

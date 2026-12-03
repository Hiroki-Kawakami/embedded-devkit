/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/i2c_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct I2c {
    address: usize,
}

impl I2c {
    pub const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn scl_low_period(self) -> Reg<SclLowPeriod, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn ctr(self) -> Reg<Ctr, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn sr(self) -> Reg<Sr, R> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn to(self) -> Reg<To, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn slave_addr(self) -> Reg<SlaveAddr, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn fifo_st(self) -> Reg<FifoSt, R> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn fifo_conf(self) -> Reg<FifoConf, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn data(self) -> Reg<Data, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn int_status(self) -> Reg<IntStatus, R> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn sda_hold(self) -> Reg<SdaHold, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn sda_sample(self) -> Reg<SdaSample, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn scl_high_period(self) -> Reg<SclHighPeriod, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn scl_start_hold(self) -> Reg<SclStartHold, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn scl_rstart_setup(self) -> Reg<SclRstartSetup, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn scl_stop_hold(self) -> Reg<SclStopHold, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn scl_stop_setup(self) -> Reg<SclStopSetup, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn filter_cfg(self) -> Reg<FilterCfg, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn clk_conf(self) -> Reg<ClkConf, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn comd(self, n: usize) -> Reg<Comd, RW> { assert!(n < 8); unsafe { Reg::new(self.address + 0x58 + n * 0x4) } }
    pub const fn scl_st_time_out(self) -> Reg<SclStTimeOut, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn scl_main_st_time_out(self) -> Reg<SclMainStTimeOut, RW> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn scl_sp_conf(self) -> Reg<SclSpConf, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn scl_stretch_conf(self) -> Reg<SclStretchConf, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0xf8) } }
    pub const fn txfifo_start_addr(self) -> Reg<TxfifoStartAddr, R> { unsafe { Reg::new(self.address + 0x100) } }
    pub const fn rxfifo_start_addr(self) -> Reg<RxfifoStartAddr, R> { unsafe { Reg::new(self.address + 0x180) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SclLowPeriod(pub u32);

impl SclLowPeriod {
    pub const fn scl_low_period(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_scl_low_period(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctr(pub u32);

impl Ctr {
    pub const fn sda_force_out(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_sda_force_out(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn scl_force_out(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_scl_force_out(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn sample_scl_level(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_sample_scl_level(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn rx_full_ack_level(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_rx_full_ack_level(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ms_mode(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ms_mode(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_trans_start(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn tx_lsb_first(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_tx_lsb_first(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn rx_lsb_first(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_rx_lsb_first(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn clk_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn arbitration_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_arbitration_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_fsm_rst(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_conf_upgate(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn slv_tx_auto_start_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_slv_tx_auto_start_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn addr_10bit_rw_check_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_addr_10bit_rw_check_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn addr_broadcasting_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_addr_broadcasting_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Sr(pub u32);

impl Sr {
    pub const fn resp_rec(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn slave_rw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn arb_lost(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn bus_busy(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn slave_addressed(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn rxfifo_cnt(self) -> u32 { get(self.0, 8, 6) }
    pub const fn stretch_cause(self) -> u32 { get(self.0, 14, 2) }
    pub const fn txfifo_cnt(self) -> u32 { get(self.0, 18, 6) }
    pub const fn scl_main_state_last(self) -> u32 { get(self.0, 24, 3) }
    pub const fn scl_state_last(self) -> u32 { get(self.0, 28, 3) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct To(pub u32);

impl To {
    pub const fn time_out_value(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_time_out_value(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn time_out_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_time_out_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlaveAddr(pub u32);

impl SlaveAddr {
    pub const fn slave_addr(self) -> u32 { get(self.0, 0, 15) }
    pub const fn set_slave_addr(&mut self, value: u32) { set(&mut self.0, 0, 15, value) }
    pub const fn addr_10bit_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_addr_10bit_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FifoSt(pub u32);

impl FifoSt {
    pub const fn rxfifo_raddr(self) -> u32 { get(self.0, 0, 5) }
    pub const fn rxfifo_waddr(self) -> u32 { get(self.0, 5, 5) }
    pub const fn txfifo_raddr(self) -> u32 { get(self.0, 10, 5) }
    pub const fn txfifo_waddr(self) -> u32 { get(self.0, 15, 5) }
    pub const fn slave_rw_point(self) -> u32 { get(self.0, 22, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FifoConf(pub u32);

impl FifoConf {
    pub const fn rxfifo_wm_thrhd(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_rxfifo_wm_thrhd(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn txfifo_wm_thrhd(self) -> u32 { get(self.0, 5, 5) }
    pub const fn set_txfifo_wm_thrhd(&mut self, value: u32) { set(&mut self.0, 5, 5, value) }
    pub const fn nonfifo_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_nonfifo_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn fifo_addr_cfg_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_fifo_addr_cfg_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn rx_fifo_rst(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_rx_fifo_rst(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn tx_fifo_rst(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_tx_fifo_rst(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn fifo_prt_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_fifo_prt_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Data(pub u32);

impl Data {
    pub const fn fifo_rdata(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_fifo_rdata(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn rxfifo_wm_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rxfifo_wm_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn txfifo_wm_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_txfifo_wm_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rxfifo_ovf_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rxfifo_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn end_detect_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_end_detect_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn byte_trans_done_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_byte_trans_done_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn arbitration_lost_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_arbitration_lost_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn mst_txfifo_udf_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_mst_txfifo_udf_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn trans_complete_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_trans_complete_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn time_out_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_time_out_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn trans_start_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_trans_start_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn nack_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_nack_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn txfifo_ovf_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_txfifo_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn rxfifo_udf_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_rxfifo_udf_int_raw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn scl_st_to_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_scl_st_to_int_raw(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn scl_main_st_to_int_raw(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_scl_main_st_to_int_raw(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn det_start_int_raw(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_det_start_int_raw(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn slave_stretch_int_raw(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slave_stretch_int_raw(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn general_call_int_raw(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_general_call_int_raw(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn slave_addr_unmatch_int_raw(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_slave_addr_unmatch_int_raw(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_rxfifo_wm_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_txfifo_wm_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_rxfifo_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_end_detect_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_byte_trans_done_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_arbitration_lost_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_mst_txfifo_udf_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_trans_complete_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_time_out_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_trans_start_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_nack_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_txfifo_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_rxfifo_udf_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_scl_st_to_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_scl_main_st_to_int_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_det_start_int_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_slave_stretch_int_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_general_call_int_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_slave_addr_unmatch_int_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn rxfifo_wm_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rxfifo_wm_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn txfifo_wm_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_txfifo_wm_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rxfifo_ovf_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rxfifo_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn end_detect_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_end_detect_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn byte_trans_done_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_byte_trans_done_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn arbitration_lost_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_arbitration_lost_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn mst_txfifo_udf_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_mst_txfifo_udf_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn trans_complete_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_trans_complete_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn time_out_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_time_out_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn trans_start_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_trans_start_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn nack_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_nack_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn txfifo_ovf_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_txfifo_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn rxfifo_udf_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_rxfifo_udf_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn scl_st_to_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_scl_st_to_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn scl_main_st_to_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_scl_main_st_to_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn det_start_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_det_start_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn slave_stretch_int_ena(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slave_stretch_int_ena(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn general_call_int_ena(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_general_call_int_ena(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn slave_addr_unmatch_int_ena(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_slave_addr_unmatch_int_ena(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntStatus(pub u32);

impl IntStatus {
    pub const fn rxfifo_wm_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn txfifo_wm_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn rxfifo_ovf_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn end_detect_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn byte_trans_done_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn arbitration_lost_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn mst_txfifo_udf_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn trans_complete_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn time_out_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn trans_start_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn nack_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn txfifo_ovf_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn rxfifo_udf_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn scl_st_to_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn scl_main_st_to_int_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn det_start_int_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn slave_stretch_int_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn general_call_int_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn slave_addr_unmatch_int_st(self) -> bool { get(self.0, 18, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SdaHold(pub u32);

impl SdaHold {
    pub const fn sda_hold_time(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_sda_hold_time(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SdaSample(pub u32);

impl SdaSample {
    pub const fn sda_sample_time(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_sda_sample_time(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SclHighPeriod(pub u32);

impl SclHighPeriod {
    pub const fn scl_high_period(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_scl_high_period(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn scl_wait_high_period(self) -> u32 { get(self.0, 9, 7) }
    pub const fn set_scl_wait_high_period(&mut self, value: u32) { set(&mut self.0, 9, 7, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SclStartHold(pub u32);

impl SclStartHold {
    pub const fn scl_start_hold_time(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_scl_start_hold_time(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SclRstartSetup(pub u32);

impl SclRstartSetup {
    pub const fn scl_rstart_setup_time(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_scl_rstart_setup_time(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SclStopHold(pub u32);

impl SclStopHold {
    pub const fn scl_stop_hold_time(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_scl_stop_hold_time(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SclStopSetup(pub u32);

impl SclStopSetup {
    pub const fn scl_stop_setup_time(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_scl_stop_setup_time(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FilterCfg(pub u32);

impl FilterCfg {
    pub const fn scl_filter_thres(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_scl_filter_thres(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn sda_filter_thres(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_sda_filter_thres(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn scl_filter_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_scl_filter_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn sda_filter_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_sda_filter_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkConf(pub u32);

impl ClkConf {
    pub const fn sclk_div_num(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_sclk_div_num(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn sclk_div_a(self) -> u32 { get(self.0, 8, 6) }
    pub const fn set_sclk_div_a(&mut self, value: u32) { set(&mut self.0, 8, 6, value) }
    pub const fn sclk_div_b(self) -> u32 { get(self.0, 14, 6) }
    pub const fn set_sclk_div_b(&mut self, value: u32) { set(&mut self.0, 14, 6, value) }
    pub const fn sclk_sel(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_sclk_sel(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn sclk_active(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_sclk_active(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Comd(pub u32);

impl Comd {
    pub const fn command(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_command(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
    pub const fn command_done(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_command_done(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SclStTimeOut(pub u32);

impl SclStTimeOut {
    pub const fn scl_st_to_i2c(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_scl_st_to_i2c(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SclMainStTimeOut(pub u32);

impl SclMainStTimeOut {
    pub const fn scl_main_st_to_i2c(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_scl_main_st_to_i2c(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SclSpConf(pub u32);

impl SclSpConf {
    pub const fn scl_rst_slv_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_scl_rst_slv_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn scl_rst_slv_num(self) -> u32 { get(self.0, 1, 5) }
    pub const fn set_scl_rst_slv_num(&mut self, value: u32) { set(&mut self.0, 1, 5, value) }
    pub const fn scl_pd_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_scl_pd_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sda_pd_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sda_pd_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SclStretchConf(pub u32);

impl SclStretchConf {
    pub const fn stretch_protect_num(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_stretch_protect_num(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
    pub const fn slave_scl_stretch_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_slave_scl_stretch_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_slave_scl_stretch_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn slave_byte_ack_ctl_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_slave_byte_ack_ctl_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn slave_byte_ack_lvl(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_slave_byte_ack_lvl(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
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
pub struct TxfifoStartAddr(pub u32);

impl TxfifoStartAddr {
    pub const fn txfifo_start_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxfifoStartAddr(pub u32);

impl RxfifoStartAddr {
    pub const fn rxfifo_start_addr(self) -> u32 { get(self.0, 0, 32) }
}

/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/i3c_mst_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct I3cMst {
    address: usize,
}

impl I3cMst {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn device_ctrl(self) -> Reg<DeviceCtrl, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn buffer_thld_ctrl(self) -> Reg<BufferThldCtrl, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn data_buffer_thld_ctrl(self) -> Reg<DataBufferThldCtrl, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn ibi_notify_ctrl(self) -> Reg<IbiNotifyCtrl, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn ibi_sir_req_payload(self) -> Reg<IbiSirReqPayload, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn ibi_sir_req_reject(self) -> Reg<IbiSirReqReject, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn int_st_ena(self) -> Reg<IntStEna, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn reset_ctrl(self) -> Reg<ResetCtrl, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn buffer_status_level(self) -> Reg<BufferStatusLevel, R> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn data_buffer_status_level(self) -> Reg<DataBufferStatusLevel, R> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn present_state0(self) -> Reg<PresentState0, R> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn present_state1(self) -> Reg<PresentState1, R> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn device_table(self) -> Reg<DeviceTable, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn time_out_value(self) -> Reg<TimeOutValue, RW> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn scl_i3c_mst_od_time(self) -> Reg<SclI3cMstOdTime, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn scl_i3c_mst_pp_time(self) -> Reg<SclI3cMstPpTime, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn scl_i2c_fm_time(self) -> Reg<SclI2cFmTime, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn scl_i2c_fmp_time(self) -> Reg<SclI2cFmpTime, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn scl_ext_low_time(self) -> Reg<SclExtLowTime, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn sda_sample_time(self) -> Reg<SdaSampleTime, RW> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn sda_hold_time(self) -> Reg<SdaHoldTime, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn scl_start_hold(self) -> Reg<SclStartHold, RW> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn scl_rstart_setup(self) -> Reg<SclRstartSetup, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn scl_stop_hold(self) -> Reg<SclStopHold, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn scl_stop_setup(self) -> Reg<SclStopSetup, RW> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn bus_free_time(self) -> Reg<BusFreeTime, RW> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn scl_termn_t_ext_low_time(self) -> Reg<SclTermnTExtLowTime, RW> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn ver_id(self) -> Reg<VerId, RW> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn ver_type(self) -> Reg<VerType, RW> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn fpga_debug_probe(self) -> Reg<FpgaDebugProbe, RW> { unsafe { Reg::new(self.address + 0xac) } }
    pub const fn rnd_eco_cs(self) -> Reg<RndEcoCs, RW> { unsafe { Reg::new(self.address + 0xb0) } }
    pub const fn rnd_eco_low(self) -> Reg<RndEcoLow, RW> { unsafe { Reg::new(self.address + 0xb4) } }
    pub const fn rnd_eco_high(self) -> Reg<RndEcoHigh, RW> { unsafe { Reg::new(self.address + 0xb8) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DeviceCtrl(pub u32);

impl DeviceCtrl {
    pub const fn reg_ba_include(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_ba_include(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_trans_start(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_trans_start(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_clk_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_clk_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_ibi_rstart_trans_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_ibi_rstart_trans_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_auto_dis_ibi_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_reg_auto_dis_ibi_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn reg_dma_rx_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_reg_dma_rx_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn reg_dma_tx_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_reg_dma_tx_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn reg_multi_slv_single_ccc_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reg_multi_slv_single_ccc_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reg_rx_bit_order(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_reg_rx_bit_order(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn reg_rx_byte_order(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_reg_rx_byte_order(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn reg_scl_pullup_force_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_scl_pullup_force_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_scl_oe_force_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_reg_scl_oe_force_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn reg_sda_pp_rd_pullup_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_reg_sda_pp_rd_pullup_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn reg_sda_rd_tbit_hlvl_pullup_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_reg_sda_rd_tbit_hlvl_pullup_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn reg_sda_pp_wr_pullup_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_reg_sda_pp_wr_pullup_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn reg_data_byte_cnt_unlatch(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_reg_data_byte_cnt_unlatch(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn reg_mem_clk_force_on(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_reg_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BufferThldCtrl(pub u32);

impl BufferThldCtrl {
    pub const fn reg_cmd_buf_empty_thld(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_cmd_buf_empty_thld(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_resp_buf_thld(self) -> u32 { get(self.0, 6, 3) }
    pub const fn set_reg_resp_buf_thld(&mut self, value: u32) { set(&mut self.0, 6, 3, value) }
    pub const fn reg_ibi_data_buf_thld(self) -> u32 { get(self.0, 12, 3) }
    pub const fn set_reg_ibi_data_buf_thld(&mut self, value: u32) { set(&mut self.0, 12, 3, value) }
    pub const fn reg_ibi_status_buf_thld(self) -> u32 { get(self.0, 18, 3) }
    pub const fn set_reg_ibi_status_buf_thld(&mut self, value: u32) { set(&mut self.0, 18, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DataBufferThldCtrl(pub u32);

impl DataBufferThldCtrl {
    pub const fn reg_tx_data_buf_thld(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_reg_tx_data_buf_thld(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn reg_rx_data_buf_thld(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_reg_rx_data_buf_thld(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IbiNotifyCtrl(pub u32);

impl IbiNotifyCtrl {
    pub const fn reg_notify_sir_rejected(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_notify_sir_rejected(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IbiSirReqPayload(pub u32);

impl IbiSirReqPayload {
    pub const fn reg_sir_req_payload(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_reg_sir_req_payload(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IbiSirReqReject(pub u32);

impl IbiSirReqReject {
    pub const fn reg_sir_req_reject(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_reg_sir_req_reject(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_tx_data_buf_thld_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_rx_data_buf_thld_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_ibi_status_thld_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_cmd_buf_empty_thld_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_resp_ready_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_nxt_cmd_req_err_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_transfer_err_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_transfer_complete_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_command_done_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_detect_start_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_resp_buf_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_ibi_data_buf_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_ibi_status_buf_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_ibi_handle_done_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_ibi_detect_int_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_cmd_ccc_mismatch_int_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn tx_data_buf_thld_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tx_data_buf_thld_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rx_data_buf_thld_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rx_data_buf_thld_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ibi_status_thld_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ibi_status_thld_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn cmd_buf_empty_thld_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_cmd_buf_empty_thld_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn resp_ready_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_resp_ready_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn nxt_cmd_req_err_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_nxt_cmd_req_err_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn transfer_err_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_transfer_err_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn transfer_complete_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_transfer_complete_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn command_done_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_command_done_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn detect_start_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_detect_start_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn resp_buf_ovf_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_resp_buf_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ibi_data_buf_ovf_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ibi_data_buf_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ibi_status_buf_ovf_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_ibi_status_buf_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn ibi_handle_done_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ibi_handle_done_int_raw(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ibi_detect_int_raw(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ibi_detect_int_raw(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn cmd_ccc_mismatch_int_raw(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_cmd_ccc_mismatch_int_raw(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn tx_data_buf_thld_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn rx_data_buf_thld_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn ibi_status_thld_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn cmd_buf_empty_thld_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn resp_ready_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn nxt_cmd_req_err_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn transfer_err_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn transfer_complete_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn command_done_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn detect_start_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn resp_buf_ovf_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn ibi_data_buf_ovf_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn ibi_status_buf_ovf_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn ibi_handle_done_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn ibi_detect_int_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn cmd_ccc_mismatch_int_st(self) -> bool { get(self.0, 15, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntStEna(pub u32);

impl IntStEna {
    pub const fn tx_data_buf_thld_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tx_data_buf_thld_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rx_data_buf_thld_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rx_data_buf_thld_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ibi_status_thld_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ibi_status_thld_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn cmd_buf_empty_thld_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_cmd_buf_empty_thld_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn resp_ready_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_resp_ready_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn nxt_cmd_req_err_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_nxt_cmd_req_err_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn transfer_err_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_transfer_err_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn transfer_complete_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_transfer_complete_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn command_done_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_command_done_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn detect_start_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_detect_start_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn resp_buf_ovf_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_resp_buf_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ibi_data_buf_ovf_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ibi_data_buf_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ibi_status_buf_ovf_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_ibi_status_buf_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn ibi_handle_done_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ibi_handle_done_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ibi_detect_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ibi_detect_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn cmd_ccc_mismatch_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_cmd_ccc_mismatch_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ResetCtrl(pub u32);

impl ResetCtrl {
    pub const fn set_reg_core_soft_rst(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_cmd_buf_rst(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_cmd_buf_rst(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_resp_buf_rst(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_resp_buf_rst(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn reg_tx_data_buf_buf_rst(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_reg_tx_data_buf_buf_rst(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn reg_rx_data_buf_rst(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reg_rx_data_buf_rst(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reg_ibi_data_buf_rst(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_reg_ibi_data_buf_rst(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn reg_ibi_status_buf_rst(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_reg_ibi_status_buf_rst(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BufferStatusLevel(pub u32);

impl BufferStatusLevel {
    pub const fn cmd_buf_empty_cnt(self) -> u32 { get(self.0, 0, 5) }
    pub const fn resp_buf_cnt(self) -> u32 { get(self.0, 8, 4) }
    pub const fn ibi_data_buf_cnt(self) -> u32 { get(self.0, 16, 4) }
    pub const fn ibi_status_buf_cnt(self) -> u32 { get(self.0, 24, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DataBufferStatusLevel(pub u32);

impl DataBufferStatusLevel {
    pub const fn tx_data_buf_empty_cnt(self) -> u32 { get(self.0, 0, 6) }
    pub const fn rx_data_buf_cnt(self) -> u32 { get(self.0, 16, 6) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PresentState0(pub u32);

impl PresentState0 {
    pub const fn sda_lvl(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn scl_lvl(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn bus_busy(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn bus_free(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn cmd_tid(self) -> u32 { get(self.0, 9, 4) }
    pub const fn scl_gen_fsm_state(self) -> u32 { get(self.0, 13, 3) }
    pub const fn ibi_ev_handle_fsm_state(self) -> u32 { get(self.0, 16, 3) }
    pub const fn i2c_mode_fsm_state(self) -> u32 { get(self.0, 19, 3) }
    pub const fn sdr_mode_fsm_state(self) -> u32 { get(self.0, 22, 4) }
    pub const fn daa_mode_fsm_state(self) -> u32 { get(self.0, 26, 3) }
    pub const fn main_fsm_state(self) -> u32 { get(self.0, 29, 3) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PresentState1(pub u32);

impl PresentState1 {
    pub const fn data_byte_cnt(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DeviceTable(pub u32);

impl DeviceTable {
    pub const fn reg_dct_daa_init_index(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_dct_daa_init_index(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_dat_daa_init_index(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_dat_daa_init_index(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn present_dct_index(self) -> u32 { get(self.0, 8, 4) }
    pub const fn present_dat_index(self) -> u32 { get(self.0, 12, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimeOutValue(pub u32);

impl TimeOutValue {
    pub const fn reg_resp_buf_to_value(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_reg_resp_buf_to_value(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn reg_resp_buf_to_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_reg_resp_buf_to_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn reg_ibi_data_buf_to_value(self) -> u32 { get(self.0, 6, 5) }
    pub const fn set_reg_ibi_data_buf_to_value(&mut self, value: u32) { set(&mut self.0, 6, 5, value) }
    pub const fn reg_ibi_data_buf_to_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_reg_ibi_data_buf_to_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn reg_ibi_status_buf_to_value(self) -> u32 { get(self.0, 12, 5) }
    pub const fn set_reg_ibi_status_buf_to_value(&mut self, value: u32) { set(&mut self.0, 12, 5, value) }
    pub const fn reg_ibi_status_buf_to_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_reg_ibi_status_buf_to_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn reg_rx_data_buf_to_value(self) -> u32 { get(self.0, 18, 5) }
    pub const fn set_reg_rx_data_buf_to_value(&mut self, value: u32) { set(&mut self.0, 18, 5, value) }
    pub const fn reg_rx_data_buf_to_en(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_reg_rx_data_buf_to_en(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SclI3cMstOdTime(pub u32);

impl SclI3cMstOdTime {
    pub const fn reg_i3c_mst_od_low_period(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_reg_i3c_mst_od_low_period(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn reg_i3c_mst_od_high_period(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_reg_i3c_mst_od_high_period(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SclI3cMstPpTime(pub u32);

impl SclI3cMstPpTime {
    pub const fn reg_i3c_mst_pp_low_period(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_i3c_mst_pp_low_period(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_i3c_mst_pp_high_period(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_i3c_mst_pp_high_period(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SclI2cFmTime(pub u32);

impl SclI2cFmTime {
    pub const fn reg_i2c_fm_low_period(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_reg_i2c_fm_low_period(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn reg_i2c_fm_high_period(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_reg_i2c_fm_high_period(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SclI2cFmpTime(pub u32);

impl SclI2cFmpTime {
    pub const fn reg_i2c_fmp_low_period(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_reg_i2c_fmp_low_period(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn reg_i2c_fmp_high_period(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_i2c_fmp_high_period(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SclExtLowTime(pub u32);

impl SclExtLowTime {
    pub const fn reg_i3c_mst_ext_low_period1(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_i3c_mst_ext_low_period1(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn reg_i3c_mst_ext_low_period2(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_reg_i3c_mst_ext_low_period2(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn reg_i3c_mst_ext_low_period3(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_i3c_mst_ext_low_period3(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn reg_i3c_mst_ext_low_period4(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_reg_i3c_mst_ext_low_period4(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SdaSampleTime(pub u32);

impl SdaSampleTime {
    pub const fn reg_sda_od_sample_time(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_reg_sda_od_sample_time(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn reg_sda_pp_sample_time(self) -> u32 { get(self.0, 9, 5) }
    pub const fn set_reg_sda_pp_sample_time(&mut self, value: u32) { set(&mut self.0, 9, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SdaHoldTime(pub u32);

impl SdaHoldTime {
    pub const fn reg_sda_od_tx_hold_time(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_reg_sda_od_tx_hold_time(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn reg_sda_pp_tx_hold_time(self) -> u32 { get(self.0, 9, 5) }
    pub const fn set_reg_sda_pp_tx_hold_time(&mut self, value: u32) { set(&mut self.0, 9, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SclStartHold(pub u32);

impl SclStartHold {
    pub const fn reg_scl_start_hold_time(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_reg_scl_start_hold_time(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn reg_start_det_hold_time(self) -> u32 { get(self.0, 9, 2) }
    pub const fn set_reg_start_det_hold_time(&mut self, value: u32) { set(&mut self.0, 9, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SclRstartSetup(pub u32);

impl SclRstartSetup {
    pub const fn reg_scl_rstart_setup_time(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_reg_scl_rstart_setup_time(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SclStopHold(pub u32);

impl SclStopHold {
    pub const fn reg_scl_stop_hold_time(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_reg_scl_stop_hold_time(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SclStopSetup(pub u32);

impl SclStopSetup {
    pub const fn reg_scl_stop_setup_time(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_reg_scl_stop_setup_time(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BusFreeTime(pub u32);

impl BusFreeTime {
    pub const fn reg_bus_free_time(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_reg_bus_free_time(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SclTermnTExtLowTime(pub u32);

impl SclTermnTExtLowTime {
    pub const fn reg_i3c_mst_termn_t_ext_low_time(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_reg_i3c_mst_termn_t_ext_low_time(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VerId(pub u32);

impl VerId {
    pub const fn reg_i3c_mst_ver_id(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_reg_i3c_mst_ver_id(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VerType(pub u32);

impl VerType {
    pub const fn reg_i3c_mst_ver_type(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_reg_i3c_mst_ver_type(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FpgaDebugProbe(pub u32);

impl FpgaDebugProbe {
    pub const fn reg_i3c_mst_fpga_debug_probe(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_reg_i3c_mst_fpga_debug_probe(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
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

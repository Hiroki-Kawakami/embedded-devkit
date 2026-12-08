/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/twai_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Twai {
    address: usize,
}

impl Twai {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn mode(self) -> Reg<Mode, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn cmd(self) -> Reg<Cmd, W> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn status(self) -> Reg<Status, R> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn interrupt(self) -> Reg<Interrupt, R> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn interrupt_enable(self) -> Reg<InterruptEnable, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn bus_timing_0(self) -> Reg<BusTiming0, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn bus_timing_1(self) -> Reg<BusTiming1, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn arb_lost_cap(self) -> Reg<ArbLostCap, R> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn err_code_cap(self) -> Reg<ErrCodeCap, R> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn err_warning_limit(self) -> Reg<ErrWarningLimit, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn rx_err_cnt(self) -> Reg<RxErrCnt, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn tx_err_cnt(self) -> Reg<TxErrCnt, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn data(self, n: usize) -> Reg<Data, RW> { assert!(n < 13); unsafe { Reg::new(self.address + 0x40 + n * 0x4) } }
    pub const fn rx_message_counter(self) -> Reg<RxMessageCounter, R> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn clock_divider(self) -> Reg<ClockDivider, RW> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn sw_standby_cfg(self) -> Reg<SwStandbyCfg, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn hw_cfg(self) -> Reg<HwCfg, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn hw_standby_cnt(self) -> Reg<HwStandbyCnt, RW> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn idle_intr_cnt(self) -> Reg<IdleIntrCnt, RW> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn eco_cfg(self) -> Reg<EcoCfg, RW> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn timestamp_data(self) -> Reg<TimestampData, R> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn timestamp_prescaler(self) -> Reg<TimestampPrescaler, RW> { unsafe { Reg::new(self.address + 0x98) } }
    pub const fn timestamp_cfg(self) -> Reg<TimestampCfg, RW> { unsafe { Reg::new(self.address + 0x9c) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Mode(pub u32);

impl Mode {
    pub const fn reset_mode(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reset_mode(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn listen_only_mode(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_listen_only_mode(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn self_test_mode(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_self_test_mode(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn acceptance_filter_mode(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_acceptance_filter_mode(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cmd(pub u32);

impl Cmd {
    pub const fn set_tx_request(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_abort_tx(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_release_buffer(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_clear_data_overrun(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_self_rx_request(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status(pub u32);

impl Status {
    pub const fn status_receive_buffer(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn status_overrun(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn status_transmit_buffer(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn status_transmission_complete(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn status_receive(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn status_transmit(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn status_err(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn status_node_bus_off(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn status_miss(self) -> bool { get(self.0, 8, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Interrupt(pub u32);

impl Interrupt {
    pub const fn receive_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn transmit_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn err_warning_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn data_overrun_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn ts_counter_ovfl_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn err_passive_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn arbitration_lost_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn bus_err_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn idle_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InterruptEnable(pub u32);

impl InterruptEnable {
    pub const fn ext_receive_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ext_receive_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ext_transmit_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ext_transmit_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ext_err_warning_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ext_err_warning_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ext_data_overrun_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ext_data_overrun_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ts_counter_ovfl_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ts_counter_ovfl_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn err_passive_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_err_passive_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn arbitration_lost_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_arbitration_lost_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn bus_err_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_bus_err_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn idle_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BusTiming0(pub u32);

impl BusTiming0 {
    pub const fn baud_presc(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_baud_presc(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
    pub const fn sync_jump_width(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_sync_jump_width(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BusTiming1(pub u32);

impl BusTiming1 {
    pub const fn time_segment1(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_time_segment1(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn time_segment2(self) -> u32 { get(self.0, 4, 3) }
    pub const fn set_time_segment2(&mut self, value: u32) { set(&mut self.0, 4, 3, value) }
    pub const fn time_sampling(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_time_sampling(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ArbLostCap(pub u32);

impl ArbLostCap {
    pub const fn arbitration_lost_capture(self) -> u32 { get(self.0, 0, 5) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ErrCodeCap(pub u32);

impl ErrCodeCap {
    pub const fn err_capture_code_segment(self) -> u32 { get(self.0, 0, 5) }
    pub const fn err_capture_code_direction(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn err_capture_code_type(self) -> u32 { get(self.0, 6, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ErrWarningLimit(pub u32);

impl ErrWarningLimit {
    pub const fn err_warning_limit(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_err_warning_limit(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxErrCnt(pub u32);

impl RxErrCnt {
    pub const fn rx_err_cnt(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_rx_err_cnt(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxErrCnt(pub u32);

impl TxErrCnt {
    pub const fn tx_err_cnt(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_tx_err_cnt(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Data(pub u32);

impl Data {
    pub const fn data(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_data(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxMessageCounter(pub u32);

impl RxMessageCounter {
    pub const fn rx_message_counter(self) -> u32 { get(self.0, 0, 7) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClockDivider(pub u32);

impl ClockDivider {
    pub const fn cd(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_cd(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn clock_off(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_clock_off(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SwStandbyCfg(pub u32);

impl SwStandbyCfg {
    pub const fn sw_standby_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_sw_standby_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn sw_standby_clr(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sw_standby_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HwCfg(pub u32);

impl HwCfg {
    pub const fn hw_standby_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_hw_standby_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HwStandbyCnt(pub u32);

impl HwStandbyCnt {
    pub const fn standby_wait_cnt(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_standby_wait_cnt(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IdleIntrCnt(pub u32);

impl IdleIntrCnt {
    pub const fn idle_intr_cnt(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_idle_intr_cnt(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EcoCfg(pub u32);

impl EcoCfg {
    pub const fn rdn_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rdn_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rdn_result(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimestampData(pub u32);

impl TimestampData {
    pub const fn timestamp_data(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimestampPrescaler(pub u32);

impl TimestampPrescaler {
    pub const fn ts_div_num(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_ts_div_num(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimestampCfg(pub u32);

impl TimestampCfg {
    pub const fn ts_enable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ts_enable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

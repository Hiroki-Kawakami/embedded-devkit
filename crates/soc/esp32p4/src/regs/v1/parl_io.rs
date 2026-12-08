/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/parl_io_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct ParlIo {
    address: usize,
}

impl ParlIo {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn rx_mode_cfg(self) -> Reg<RxModeCfg, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn rx_data_cfg(self) -> Reg<RxDataCfg, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn rx_genrl_cfg(self) -> Reg<RxGenrlCfg, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn rx_start_cfg(self) -> Reg<RxStartCfg, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn tx_data_cfg(self) -> Reg<TxDataCfg, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn tx_start_cfg(self) -> Reg<TxStartCfg, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn tx_genrl_cfg(self) -> Reg<TxGenrlCfg, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn fifo_cfg(self) -> Reg<FifoCfg, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn reg_update(self) -> Reg<RegUpdate, W> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn st(self) -> Reg<St, R> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn rx_st0(self) -> Reg<RxSt0, R> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn rx_st1(self) -> Reg<RxSt1, R> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn tx_st0(self) -> Reg<TxSt0, R> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn rx_clk_cfg(self) -> Reg<RxClkCfg, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn tx_clk_cfg(self) -> Reg<TxClkCfg, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn clk(self) -> Reg<Clk, RW> { unsafe { Reg::new(self.address + 0x120) } }
    pub const fn version(self) -> Reg<Version, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxModeCfg(pub u32);

impl RxModeCfg {
    pub const fn rx_ext_en_sel(self) -> u32 { get(self.0, 21, 4) }
    pub const fn set_rx_ext_en_sel(&mut self, value: u32) { set(&mut self.0, 21, 4, value) }
    pub const fn rx_sw_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_rx_sw_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn rx_ext_en_inv(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_rx_ext_en_inv(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn rx_pulse_submode_sel(self) -> u32 { get(self.0, 27, 3) }
    pub const fn set_rx_pulse_submode_sel(&mut self, value: u32) { set(&mut self.0, 27, 3, value) }
    pub const fn rx_smp_mode_sel(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_rx_smp_mode_sel(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxDataCfg(pub u32);

impl RxDataCfg {
    pub const fn rx_bitlen(self) -> u32 { get(self.0, 9, 19) }
    pub const fn set_rx_bitlen(&mut self, value: u32) { set(&mut self.0, 9, 19, value) }
    pub const fn rx_data_order_inv(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_rx_data_order_inv(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn rx_bus_wid_sel(self) -> u32 { get(self.0, 29, 3) }
    pub const fn set_rx_bus_wid_sel(&mut self, value: u32) { set(&mut self.0, 29, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxGenrlCfg(pub u32);

impl RxGenrlCfg {
    pub const fn rx_gating_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_rx_gating_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn rx_timeout_thres(self) -> u32 { get(self.0, 13, 16) }
    pub const fn set_rx_timeout_thres(&mut self, value: u32) { set(&mut self.0, 13, 16, value) }
    pub const fn rx_timeout_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_rx_timeout_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn rx_eof_gen_sel(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_rx_eof_gen_sel(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxStartCfg(pub u32);

impl RxStartCfg {
    pub const fn rx_start(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_rx_start(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxDataCfg(pub u32);

impl TxDataCfg {
    pub const fn tx_bitlen(self) -> u32 { get(self.0, 9, 19) }
    pub const fn set_tx_bitlen(&mut self, value: u32) { set(&mut self.0, 9, 19, value) }
    pub const fn tx_data_order_inv(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_tx_data_order_inv(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn tx_bus_wid_sel(self) -> u32 { get(self.0, 29, 3) }
    pub const fn set_tx_bus_wid_sel(&mut self, value: u32) { set(&mut self.0, 29, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxStartCfg(pub u32);

impl TxStartCfg {
    pub const fn tx_start(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_tx_start(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxGenrlCfg(pub u32);

impl TxGenrlCfg {
    pub const fn tx_eof_gen_sel(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_tx_eof_gen_sel(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn tx_idle_value(self) -> u32 { get(self.0, 14, 16) }
    pub const fn set_tx_idle_value(&mut self, value: u32) { set(&mut self.0, 14, 16, value) }
    pub const fn tx_gating_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_tx_gating_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn tx_valid_output_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_tx_valid_output_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FifoCfg(pub u32);

impl FifoCfg {
    pub const fn tx_fifo_srst(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_tx_fifo_srst(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn rx_fifo_srst(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_rx_fifo_srst(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegUpdate(pub u32);

impl RegUpdate {
    pub const fn set_rx_reg_update(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct St(pub u32);

impl St {
    pub const fn tx_ready(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn tx_fifo_rempty_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tx_fifo_rempty_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rx_fifo_wovf_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rx_fifo_wovf_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn tx_eof_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_tx_eof_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn tx_fifo_rempty_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tx_fifo_rempty_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rx_fifo_wovf_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rx_fifo_wovf_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn tx_eof_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_tx_eof_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn tx_fifo_rempty_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn rx_fifo_wovf_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn tx_eof_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_tx_fifo_rempty_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_rx_fifo_wovf_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_tx_eof_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxSt0(pub u32);

impl RxSt0 {
    pub const fn rx_cnt(self) -> u32 { get(self.0, 8, 5) }
    pub const fn rx_fifo_wr_bit_cnt(self) -> u32 { get(self.0, 13, 19) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxSt1(pub u32);

impl RxSt1 {
    pub const fn rx_fifo_rd_bit_cnt(self) -> u32 { get(self.0, 13, 19) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxSt0(pub u32);

impl TxSt0 {
    pub const fn tx_cnt(self) -> u32 { get(self.0, 6, 7) }
    pub const fn tx_fifo_rd_bit_cnt(self) -> u32 { get(self.0, 13, 19) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxClkCfg(pub u32);

impl RxClkCfg {
    pub const fn rx_clk_i_inv(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_rx_clk_i_inv(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn rx_clk_o_inv(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_rx_clk_o_inv(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxClkCfg(pub u32);

impl TxClkCfg {
    pub const fn tx_clk_i_inv(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_tx_clk_i_inv(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn tx_clk_o_inv(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_tx_clk_o_inv(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Clk(pub u32);

impl Clk {
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Version(pub u32);

impl Version {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

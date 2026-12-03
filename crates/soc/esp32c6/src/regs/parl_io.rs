/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/parl_io_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct ParlIo {
    address: usize,
}

impl ParlIo {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn rx_cfg0(self) -> Reg<RxCfg0, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn rx_cfg1(self) -> Reg<RxCfg1, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn tx_cfg0(self) -> Reg<TxCfg0, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn tx_cfg1(self) -> Reg<TxCfg1, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn st(self) -> Reg<St, R> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn clk(self) -> Reg<Clk, RW> { unsafe { Reg::new(self.address + 0x120) } }
    pub const fn version(self) -> Reg<Version, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxCfg0(pub u32);

impl RxCfg0 {
    pub const fn rx_eof_gen_sel(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rx_eof_gen_sel(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rx_start(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rx_start(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rx_data_bytelen(self) -> u32 { get(self.0, 2, 16) }
    pub const fn set_rx_data_bytelen(&mut self, value: u32) { set(&mut self.0, 2, 16, value) }
    pub const fn rx_sw_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_rx_sw_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn rx_pulse_submode_sel(self) -> u32 { get(self.0, 19, 4) }
    pub const fn set_rx_pulse_submode_sel(&mut self, value: u32) { set(&mut self.0, 19, 4, value) }
    pub const fn rx_level_submode_sel(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_rx_level_submode_sel(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn rx_smp_mode_sel(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_rx_smp_mode_sel(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
    pub const fn rx_clk_edge_sel(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_rx_clk_edge_sel(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn rx_bit_pack_order(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_rx_bit_pack_order(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn rx_bus_wid_sel(self) -> u32 { get(self.0, 28, 3) }
    pub const fn set_rx_bus_wid_sel(&mut self, value: u32) { set(&mut self.0, 28, 3, value) }
    pub const fn rx_fifo_srst(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_rx_fifo_srst(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxCfg1(pub u32);

impl RxCfg1 {
    pub const fn set_rx_reg_update(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn rx_timeout_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_rx_timeout_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn rx_ext_en_sel(self) -> u32 { get(self.0, 12, 4) }
    pub const fn set_rx_ext_en_sel(&mut self, value: u32) { set(&mut self.0, 12, 4, value) }
    pub const fn rx_timeout_threshold(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_rx_timeout_threshold(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxCfg0(pub u32);

impl TxCfg0 {
    pub const fn tx_bytelen(self) -> u32 { get(self.0, 2, 16) }
    pub const fn set_tx_bytelen(&mut self, value: u32) { set(&mut self.0, 2, 16, value) }
    pub const fn tx_gating_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_tx_gating_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn tx_start(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_tx_start(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn tx_hw_valid_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_tx_hw_valid_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn tx_smp_edge_sel(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_tx_smp_edge_sel(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn tx_bit_unpack_order(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_tx_bit_unpack_order(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn tx_bus_wid_sel(self) -> u32 { get(self.0, 27, 3) }
    pub const fn set_tx_bus_wid_sel(&mut self, value: u32) { set(&mut self.0, 27, 3, value) }
    pub const fn tx_fifo_srst(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_tx_fifo_srst(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxCfg1(pub u32);

impl TxCfg1 {
    pub const fn tx_idle_value(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_tx_idle_value(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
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
    pub const fn rx_fifo_wfull_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rx_fifo_wfull_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn tx_eof_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_tx_eof_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn tx_fifo_rempty_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tx_fifo_rempty_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rx_fifo_wfull_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rx_fifo_wfull_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn tx_eof_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_tx_eof_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn tx_fifo_rempty_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn rx_fifo_wfull_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn tx_eof_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_tx_fifo_rempty_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_rx_fifo_wfull_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_tx_eof_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Clk(pub u32);

impl Clk {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Version(pub u32);

impl Version {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

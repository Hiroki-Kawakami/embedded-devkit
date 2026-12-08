/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/bitscrambler_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Bitscrambler {
    address: usize,
}

impl Bitscrambler {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn tx_inst_cfg0(self) -> Reg<TxInstCfg0, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn tx_inst_cfg1(self) -> Reg<TxInstCfg1, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn rx_inst_cfg0(self) -> Reg<RxInstCfg0, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn rx_inst_cfg1(self) -> Reg<RxInstCfg1, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn tx_lut_cfg0(self) -> Reg<TxLutCfg0, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn tx_lut_cfg1(self) -> Reg<TxLutCfg1, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn rx_lut_cfg0(self) -> Reg<RxLutCfg0, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn rx_lut_cfg1(self) -> Reg<RxLutCfg1, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn tx_tailing_bits(self) -> Reg<TxTailingBits, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn rx_tailing_bits(self) -> Reg<RxTailingBits, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn tx_ctrl(self) -> Reg<TxCtrl, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn rx_ctrl(self) -> Reg<RxCtrl, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn tx_state(self) -> Reg<TxState, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn rx_state(self) -> Reg<RxState, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn sys(self) -> Reg<Sys, RW> { unsafe { Reg::new(self.address + 0xf8) } }
    pub const fn version(self) -> Reg<Version, RW> { unsafe { Reg::new(self.address + 0xfc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxInstCfg0(pub u32);

impl TxInstCfg0 {
    pub const fn tx_inst_idx(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_tx_inst_idx(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn tx_inst_pos(self) -> u32 { get(self.0, 3, 4) }
    pub const fn set_tx_inst_pos(&mut self, value: u32) { set(&mut self.0, 3, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxInstCfg1(pub u32);

impl TxInstCfg1 {
    pub const fn tx_inst(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_tx_inst(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxInstCfg0(pub u32);

impl RxInstCfg0 {
    pub const fn rx_inst_idx(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_rx_inst_idx(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn rx_inst_pos(self) -> u32 { get(self.0, 3, 4) }
    pub const fn set_rx_inst_pos(&mut self, value: u32) { set(&mut self.0, 3, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxInstCfg1(pub u32);

impl RxInstCfg1 {
    pub const fn rx_inst(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rx_inst(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxLutCfg0(pub u32);

impl TxLutCfg0 {
    pub const fn tx_lut_idx(self) -> u32 { get(self.0, 0, 11) }
    pub const fn set_tx_lut_idx(&mut self, value: u32) { set(&mut self.0, 0, 11, value) }
    pub const fn tx_lut_mode(self) -> u32 { get(self.0, 11, 2) }
    pub const fn set_tx_lut_mode(&mut self, value: u32) { set(&mut self.0, 11, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxLutCfg1(pub u32);

impl TxLutCfg1 {
    pub const fn tx_lut(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_tx_lut(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxLutCfg0(pub u32);

impl RxLutCfg0 {
    pub const fn rx_lut_idx(self) -> u32 { get(self.0, 0, 11) }
    pub const fn set_rx_lut_idx(&mut self, value: u32) { set(&mut self.0, 0, 11, value) }
    pub const fn rx_lut_mode(self) -> u32 { get(self.0, 11, 2) }
    pub const fn set_rx_lut_mode(&mut self, value: u32) { set(&mut self.0, 11, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxLutCfg1(pub u32);

impl RxLutCfg1 {
    pub const fn rx_lut(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rx_lut(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxTailingBits(pub u32);

impl TxTailingBits {
    pub const fn tx_tailing_bits(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_tx_tailing_bits(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxTailingBits(pub u32);

impl RxTailingBits {
    pub const fn rx_tailing_bits(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_rx_tailing_bits(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxCtrl(pub u32);

impl TxCtrl {
    pub const fn tx_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tx_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tx_pause(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tx_pause(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn tx_halt(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_tx_halt(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn tx_eof_mode(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tx_eof_mode(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn tx_cond_mode(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_tx_cond_mode(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn tx_fetch_mode(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_tx_fetch_mode(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn tx_halt_mode(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_tx_halt_mode(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn tx_rd_dummy(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_tx_rd_dummy(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_tx_fifo_rst(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxCtrl(pub u32);

impl RxCtrl {
    pub const fn rx_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rx_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rx_pause(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_rx_pause(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rx_halt(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rx_halt(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn rx_eof_mode(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_rx_eof_mode(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn rx_cond_mode(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_rx_cond_mode(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn rx_fetch_mode(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_rx_fetch_mode(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn rx_halt_mode(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_rx_halt_mode(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn rx_rd_dummy(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_rx_rd_dummy(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_rx_fifo_rst(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxState(pub u32);

impl TxState {
    pub const fn tx_in_idle(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn tx_in_run(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn tx_in_wait(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn tx_in_pause(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn tx_fifo_empty(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn tx_eof_get_cnt(self) -> u32 { get(self.0, 16, 14) }
    pub const fn tx_eof_overload(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_tx_eof_trace_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxState(pub u32);

impl RxState {
    pub const fn rx_in_idle(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn rx_in_run(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn rx_in_wait(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn rx_in_pause(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn rx_fifo_full(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn rx_eof_get_cnt(self) -> u32 { get(self.0, 16, 14) }
    pub const fn rx_eof_overload(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_rx_eof_trace_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Sys(pub u32);

impl Sys {
    pub const fn loop_mode(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_loop_mode(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Version(pub u32);

impl Version {
    pub const fn bitscrambler_ver(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_bitscrambler_ver(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

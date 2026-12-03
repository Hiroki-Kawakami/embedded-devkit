/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/gpio_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Gpio {
    address: usize,
}

impl Gpio {
    pub const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn bt_select(self) -> Reg<BtSelect, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn out(self) -> Reg<Out, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn out_w1ts(self) -> Reg<OutW1ts, W> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn out_w1tc(self) -> Reg<OutW1tc, W> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn out1(self) -> Reg<Out1, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn out1_w1ts(self) -> Reg<Out1W1ts, W> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn out1_w1tc(self) -> Reg<Out1W1tc, W> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn sdio_select(self) -> Reg<SdioSelect, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn enable(self) -> Reg<Enable, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn enable_w1ts(self) -> Reg<EnableW1ts, W> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn enable_w1tc(self) -> Reg<EnableW1tc, W> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn enable1(self) -> Reg<Enable1, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn enable1_w1ts(self) -> Reg<Enable1W1ts, W> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn enable1_w1tc(self) -> Reg<Enable1W1tc, W> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn strap(self) -> Reg<Strap, R> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn r#in(self) -> Reg<In, R> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn in1(self) -> Reg<In1, R> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn status(self) -> Reg<Status, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn status_w1ts(self) -> Reg<StatusW1ts, W> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn status_w1tc(self) -> Reg<StatusW1tc, W> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn status1(self) -> Reg<Status1, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn status1_w1ts(self) -> Reg<Status1W1ts, W> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn status1_w1tc(self) -> Reg<Status1W1tc, W> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn pcpu_int(self) -> Reg<PcpuInt, R> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn pcpu_nmi_int(self) -> Reg<PcpuNmiInt, R> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn cpusdio_int(self) -> Reg<CpusdioInt, R> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn pcpu_int1(self) -> Reg<PcpuInt1, R> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn pcpu_nmi_int1(self) -> Reg<PcpuNmiInt1, R> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn cpusdio_int1(self) -> Reg<CpusdioInt1, R> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn pin(self, n: usize) -> Reg<Pin, RW> { assert!(n < 35); unsafe { Reg::new(self.address + 0x74 + n * 0x4) } }
    pub const fn status_next(self) -> Reg<StatusNext, R> { unsafe { Reg::new(self.address + 0x14c) } }
    pub const fn status_next1(self) -> Reg<StatusNext1, R> { unsafe { Reg::new(self.address + 0x150) } }
    pub const fn func_in_sel_cfg(self, n: usize) -> Reg<FuncInSelCfg, RW> { assert!(n < 125); unsafe { Reg::new(self.address + 0x154 + n * 0x4) } }
    pub const fn func_out_sel_cfg(self, n: usize) -> Reg<FuncOutSelCfg, RW> { assert!(n < 35); unsafe { Reg::new(self.address + 0x554 + n * 0x4) } }
    pub const fn clock_gate(self) -> Reg<ClockGate, RW> { unsafe { Reg::new(self.address + 0x62c) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x6fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BtSelect(pub u32);

impl BtSelect {
    pub const fn bt_sel(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_bt_sel(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Out(pub u32);

impl Out {
    pub const fn out_data_orig(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_out_data_orig(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutW1ts(pub u32);

impl OutW1ts {
    pub const fn set_out_w1ts(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OutW1tc(pub u32);

impl OutW1tc {
    pub const fn set_out_w1tc(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Out1(pub u32);

impl Out1 {
    pub const fn out1_data_orig(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_out1_data_orig(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Out1W1ts(pub u32);

impl Out1W1ts {
    pub const fn set_out1_w1ts(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Out1W1tc(pub u32);

impl Out1W1tc {
    pub const fn set_out1_w1tc(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SdioSelect(pub u32);

impl SdioSelect {
    pub const fn sdio_sel(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_sdio_sel(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Enable(pub u32);

impl Enable {
    pub const fn enable_data(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_enable_data(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EnableW1ts(pub u32);

impl EnableW1ts {
    pub const fn set_enable_w1ts(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EnableW1tc(pub u32);

impl EnableW1tc {
    pub const fn set_enable_w1tc(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Enable1(pub u32);

impl Enable1 {
    pub const fn enable1_data(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_enable1_data(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Enable1W1ts(pub u32);

impl Enable1W1ts {
    pub const fn set_enable1_w1ts(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Enable1W1tc(pub u32);

impl Enable1W1tc {
    pub const fn set_enable1_w1tc(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Strap(pub u32);

impl Strap {
    pub const fn strapping(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct In(pub u32);

impl In {
    pub const fn in_data_next(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct In1(pub u32);

impl In1 {
    pub const fn in1_data_next(self) -> u32 { get(self.0, 0, 3) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status(pub u32);

impl Status {
    pub const fn status_interrupt(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_status_interrupt(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct StatusW1ts(pub u32);

impl StatusW1ts {
    pub const fn set_status_w1ts(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct StatusW1tc(pub u32);

impl StatusW1tc {
    pub const fn set_status_w1tc(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status1(pub u32);

impl Status1 {
    pub const fn status1_interrupt(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_status1_interrupt(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status1W1ts(pub u32);

impl Status1W1ts {
    pub const fn set_status1_w1ts(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status1W1tc(pub u32);

impl Status1W1tc {
    pub const fn set_status1_w1tc(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PcpuInt(pub u32);

impl PcpuInt {
    pub const fn procpu_int(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PcpuNmiInt(pub u32);

impl PcpuNmiInt {
    pub const fn procpu_nmi_int(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CpusdioInt(pub u32);

impl CpusdioInt {
    pub const fn sdio_int(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PcpuInt1(pub u32);

impl PcpuInt1 {
    pub const fn procpu_int1(self) -> u32 { get(self.0, 0, 3) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PcpuNmiInt1(pub u32);

impl PcpuNmiInt1 {
    pub const fn procpu_nmi_int1(self) -> u32 { get(self.0, 0, 3) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CpusdioInt1(pub u32);

impl CpusdioInt1 {
    pub const fn sdio_int1(self) -> u32 { get(self.0, 0, 3) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pin(pub u32);

impl Pin {
    pub const fn pin_sync2_bypass(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_pin_sync2_bypass(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn pin_pad_driver(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_pin_pad_driver(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn pin_sync1_bypass(self) -> u32 { get(self.0, 3, 2) }
    pub const fn set_pin_sync1_bypass(&mut self, value: u32) { set(&mut self.0, 3, 2, value) }
    pub const fn pin_int_type(self) -> u32 { get(self.0, 7, 3) }
    pub const fn set_pin_int_type(&mut self, value: u32) { set(&mut self.0, 7, 3, value) }
    pub const fn pin_wakeup_enable(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_pin_wakeup_enable(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn pin_config(self) -> u32 { get(self.0, 11, 2) }
    pub const fn set_pin_config(&mut self, value: u32) { set(&mut self.0, 11, 2, value) }
    pub const fn pin_int_ena(self) -> u32 { get(self.0, 13, 5) }
    pub const fn set_pin_int_ena(&mut self, value: u32) { set(&mut self.0, 13, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct StatusNext(pub u32);

impl StatusNext {
    pub const fn status_interrupt_next(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct StatusNext1(pub u32);

impl StatusNext1 {
    pub const fn status_interrupt_next1(self) -> u32 { get(self.0, 0, 3) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FuncInSelCfg(pub u32);

impl FuncInSelCfg {
    pub const fn func_in_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_func_in_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn func_in_inv_sel(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_func_in_inv_sel(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sig_in_sel(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sig_in_sel(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FuncOutSelCfg(pub u32);

impl FuncOutSelCfg {
    pub const fn func_out_sel(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_func_out_sel(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn func_out_inv_sel(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_func_out_inv_sel(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn func_oen_sel(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_func_oen_sel(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn func_oen_inv_sel(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_func_oen_inv_sel(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClockGate(pub u32);

impl ClockGate {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}

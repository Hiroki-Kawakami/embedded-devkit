/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/sha_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Sha {
    address: usize,
}

impl Sha {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn mode(self) -> Reg<Mode, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn t_string(self) -> Reg<TString, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn t_length(self) -> Reg<TLength, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn dma_block_num(self) -> Reg<DmaBlockNum, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn start(self) -> Reg<Start, R> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn r#continue(self) -> Reg<Continue, R> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn busy(self) -> Reg<Busy, R> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn dma_start(self) -> Reg<DmaStart, W> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn dma_continue(self) -> Reg<DmaContinue, W> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn clear_irq(self) -> Reg<ClearIrq, W> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn irq_ena(self) -> Reg<IrqEna, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn h_mem(self) -> Reg<HMem, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn m_mem(self) -> Reg<MMem, RW> { unsafe { Reg::new(self.address + 0x80) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Mode(pub u32);

impl Mode {
    pub const fn mode(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_mode(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TString(pub u32);

impl TString {
    pub const fn t_string(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_t_string(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TLength(pub u32);

impl TLength {
    pub const fn t_length(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_t_length(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaBlockNum(pub u32);

impl DmaBlockNum {
    pub const fn dma_block_num(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_dma_block_num(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Start(pub u32);

impl Start {
    pub const fn start(self) -> u32 { get(self.0, 1, 31) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Continue(pub u32);

impl Continue {
    pub const fn r#continue(self) -> u32 { get(self.0, 1, 31) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Busy(pub u32);

impl Busy {
    pub const fn busy_state(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaStart(pub u32);

impl DmaStart {
    pub const fn set_dma_start(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaContinue(pub u32);

impl DmaContinue {
    pub const fn set_dma_continue(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClearIrq(pub u32);

impl ClearIrq {
    pub const fn set_clear_interrupt(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqEna(pub u32);

impl IrqEna {
    pub const fn interrupt_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_interrupt_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 30) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 30, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HMem(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MMem(pub u32);

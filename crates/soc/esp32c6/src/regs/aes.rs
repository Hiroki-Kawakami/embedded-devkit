/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/aes_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Aes {
    address: usize,
}

impl Aes {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn key(self, n: usize) -> Reg<Key, RW> { assert!(n < 8); unsafe { Reg::new(self.address + 0x0 + n * 0x4) } }
    pub const fn text_in(self, n: usize) -> Reg<TextIn, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x20 + n * 0x4) } }
    pub const fn text_out(self, n: usize) -> Reg<TextOut, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x30 + n * 0x4) } }
    pub const fn mode(self) -> Reg<Mode, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn endian(self) -> Reg<Endian, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn trigger(self) -> Reg<Trigger, W> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn state(self) -> Reg<State, R> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn iv_mem(self) -> Reg<IvMem, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn h_mem(self) -> Reg<HMem, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn j0_mem(self) -> Reg<J0Mem, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn t0_mem(self) -> Reg<T0Mem, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn dma_enable(self) -> Reg<DmaEnable, RW> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn block_mode(self) -> Reg<BlockMode, RW> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn block_num(self) -> Reg<BlockNum, RW> { unsafe { Reg::new(self.address + 0x98) } }
    pub const fn inc_sel(self) -> Reg<IncSel, RW> { unsafe { Reg::new(self.address + 0x9c) } }
    pub const fn aad_block_num(self) -> Reg<AadBlockNum, RW> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn remainder_bit_num(self) -> Reg<RemainderBitNum, RW> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn r#continue(self) -> Reg<Continue, W> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn int_clear(self) -> Reg<IntClear, W> { unsafe { Reg::new(self.address + 0xac) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0xb0) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0xb4) } }
    pub const fn dma_exit(self) -> Reg<DmaExit, W> { unsafe { Reg::new(self.address + 0xb8) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Key(pub u32);

impl Key {
    pub const fn key(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_key(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TextIn(pub u32);

impl TextIn {
    pub const fn text_in(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_text_in(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TextOut(pub u32);

impl TextOut {
    pub const fn text_out(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_text_out(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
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
pub struct Endian(pub u32);

impl Endian {
    pub const fn endian(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_endian(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Trigger(pub u32);

impl Trigger {
    pub const fn set_trigger(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct State(pub u32);

impl State {
    pub const fn state(self) -> u32 { get(self.0, 0, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IvMem(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HMem(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct J0Mem(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct T0Mem(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaEnable(pub u32);

impl DmaEnable {
    pub const fn dma_enable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dma_enable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BlockMode(pub u32);

impl BlockMode {
    pub const fn block_mode(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_block_mode(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BlockNum(pub u32);

impl BlockNum {
    pub const fn block_num(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_block_num(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IncSel(pub u32);

impl IncSel {
    pub const fn inc_sel(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_inc_sel(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AadBlockNum(pub u32);

impl AadBlockNum {
    pub const fn aad_block_num(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_aad_block_num(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RemainderBitNum(pub u32);

impl RemainderBitNum {
    pub const fn remainder_bit_num(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_remainder_bit_num(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Continue(pub u32);

impl Continue {
    pub const fn set_continue(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClear(pub u32);

impl IntClear {
    pub const fn set_int_clear(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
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
pub struct DmaExit(pub u32);

impl DmaExit {
    pub const fn set_dma_exit(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

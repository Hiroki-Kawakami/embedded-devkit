/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/hmac_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Hmac {
    address: usize,
}

impl Hmac {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn set_start(self) -> Reg<SetStart, W> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn set_para_purpose(self) -> Reg<SetParaPurpose, W> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn set_para_key(self) -> Reg<SetParaKey, W> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn set_para_finish(self) -> Reg<SetParaFinish, W> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn set_message_one(self) -> Reg<SetMessageOne, W> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn set_message_ing(self) -> Reg<SetMessageIng, W> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn set_message_end(self) -> Reg<SetMessageEnd, W> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn set_result_finish(self) -> Reg<SetResultFinish, W> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn set_invalidate_jtag(self) -> Reg<SetInvalidateJtag, W> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn set_invalidate_ds(self) -> Reg<SetInvalidateDs, W> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn query_error(self) -> Reg<QueryError, R> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn query_busy(self) -> Reg<QueryBusy, R> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn wr_message_mem(self) -> Reg<WrMessageMem, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn rd_result_mem(self) -> Reg<RdResultMem, RW> { unsafe { Reg::new(self.address + 0xc0) } }
    pub const fn set_message_pad(self) -> Reg<SetMessagePad, W> { unsafe { Reg::new(self.address + 0xf0) } }
    pub const fn one_block(self) -> Reg<OneBlock, W> { unsafe { Reg::new(self.address + 0xf4) } }
    pub const fn soft_jtag_ctrl(self) -> Reg<SoftJtagCtrl, W> { unsafe { Reg::new(self.address + 0xf8) } }
    pub const fn wr_jtag(self) -> Reg<WrJtag, W> { unsafe { Reg::new(self.address + 0xfc) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x1fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetStart(pub u32);

impl SetStart {
    pub const fn set_set_start(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetParaPurpose(pub u32);

impl SetParaPurpose {
    pub const fn set_purpose_set(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetParaKey(pub u32);

impl SetParaKey {
    pub const fn set_key_set(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetParaFinish(pub u32);

impl SetParaFinish {
    pub const fn set_set_para_end(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetMessageOne(pub u32);

impl SetMessageOne {
    pub const fn set_set_text_one(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetMessageIng(pub u32);

impl SetMessageIng {
    pub const fn set_set_text_ing(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetMessageEnd(pub u32);

impl SetMessageEnd {
    pub const fn set_set_text_end(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetResultFinish(pub u32);

impl SetResultFinish {
    pub const fn set_set_result_end(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetInvalidateJtag(pub u32);

impl SetInvalidateJtag {
    pub const fn set_set_invalidate_jtag(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetInvalidateDs(pub u32);

impl SetInvalidateDs {
    pub const fn set_set_invalidate_ds(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct QueryError(pub u32);

impl QueryError {
    pub const fn qurey_check(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct QueryBusy(pub u32);

impl QueryBusy {
    pub const fn busy_state(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WrMessageMem(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdResultMem(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetMessagePad(pub u32);

impl SetMessagePad {
    pub const fn set_set_text_pad(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OneBlock(pub u32);

impl OneBlock {
    pub const fn set_set_one_block(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SoftJtagCtrl(pub u32);

impl SoftJtagCtrl {
    pub const fn set_soft_jtag_ctrl(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WrJtag(pub u32);

impl WrJtag {
    pub const fn set_wr_jtag(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 30) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 30, value) }
}

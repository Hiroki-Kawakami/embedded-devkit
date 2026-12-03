/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/ds_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Ds {
    address: usize,
}

impl Ds {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn y_mem(self) -> Reg<YMem, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn m_mem(self) -> Reg<MMem, RW> { unsafe { Reg::new(self.address + 0x200) } }
    pub const fn rb_mem(self) -> Reg<RbMem, RW> { unsafe { Reg::new(self.address + 0x400) } }
    pub const fn box_mem(self) -> Reg<BoxMem, RW> { unsafe { Reg::new(self.address + 0x600) } }
    pub const fn iv_mem(self) -> Reg<IvMem, RW> { unsafe { Reg::new(self.address + 0x630) } }
    pub const fn x_mem(self) -> Reg<XMem, RW> { unsafe { Reg::new(self.address + 0x800) } }
    pub const fn z_mem(self) -> Reg<ZMem, RW> { unsafe { Reg::new(self.address + 0xa00) } }
    pub const fn set_start(self) -> Reg<SetStart, W> { unsafe { Reg::new(self.address + 0xe00) } }
    pub const fn set_continue(self) -> Reg<SetContinue, W> { unsafe { Reg::new(self.address + 0xe04) } }
    pub const fn set_finish(self) -> Reg<SetFinish, W> { unsafe { Reg::new(self.address + 0xe08) } }
    pub const fn query_busy(self) -> Reg<QueryBusy, R> { unsafe { Reg::new(self.address + 0xe0c) } }
    pub const fn query_key_wrong(self) -> Reg<QueryKeyWrong, R> { unsafe { Reg::new(self.address + 0xe10) } }
    pub const fn query_check(self) -> Reg<QueryCheck, R> { unsafe { Reg::new(self.address + 0xe14) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0xe20) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct YMem(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MMem(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RbMem(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BoxMem(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IvMem(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct XMem(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ZMem(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetStart(pub u32);

impl SetStart {
    pub const fn set_set_start(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetContinue(pub u32);

impl SetContinue {
    pub const fn set_set_continue(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetFinish(pub u32);

impl SetFinish {
    pub const fn set_set_finish(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct QueryBusy(pub u32);

impl QueryBusy {
    pub const fn query_busy(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct QueryKeyWrong(pub u32);

impl QueryKeyWrong {
    pub const fn query_key_wrong(self) -> u32 { get(self.0, 0, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct QueryCheck(pub u32);

impl QueryCheck {
    pub const fn md_error(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn padding_bad(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 30) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 30, value) }
}

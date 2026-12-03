/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/clint_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Clint {
    address: usize,
}

impl Clint {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn mint_sip(self) -> Reg<MintSip, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn mint_timectl(self) -> Reg<MintTimectl, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn mint_mtime_l(self) -> Reg<MintMtimeL, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn mint_mtime_h(self) -> Reg<MintMtimeH, R> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn mint_mtimecmp_l(self) -> Reg<MintMtimecmpL, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn mint_mtimecmp_h(self) -> Reg<MintMtimecmpH, R> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn uint_sip(self) -> Reg<UintSip, RW> { unsafe { Reg::new(self.address + 0x400) } }
    pub const fn uint_timectl(self) -> Reg<UintTimectl, RW> { unsafe { Reg::new(self.address + 0x404) } }
    pub const fn uint_utime_l(self) -> Reg<UintUtimeL, RW> { unsafe { Reg::new(self.address + 0x408) } }
    pub const fn uint_utime_h(self) -> Reg<UintUtimeH, R> { unsafe { Reg::new(self.address + 0x40c) } }
    pub const fn uint_utimecmp_l(self) -> Reg<UintUtimecmpL, RW> { unsafe { Reg::new(self.address + 0x410) } }
    pub const fn uint_utimecmp_h(self) -> Reg<UintUtimecmpH, R> { unsafe { Reg::new(self.address + 0x414) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MintSip(pub u32);

impl MintSip {
    pub const fn cpu_mint_sip(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cpu_mint_sip(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MintTimectl(pub u32);

impl MintTimectl {
    pub const fn mint_sampling_mode(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_mint_sampling_mode(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn mint_counter_overflow(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_mint_counter_overflow(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mint_timerint_pending(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mint_timerint_pending(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn mint_timerint_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mint_timerint_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mint_counter_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mint_counter_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MintMtimeL(pub u32);

impl MintMtimeL {
    pub const fn cpu_mint_mtime_l(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_cpu_mint_mtime_l(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MintMtimeH(pub u32);

impl MintMtimeH {
    pub const fn cpu_mint_mtime_h(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MintMtimecmpL(pub u32);

impl MintMtimecmpL {
    pub const fn cpu_mint_mtimecmp_l(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_cpu_mint_mtimecmp_l(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MintMtimecmpH(pub u32);

impl MintMtimecmpH {
    pub const fn cpu_mint_mtimecmp_h(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UintSip(pub u32);

impl UintSip {
    pub const fn cpu_uint_sip(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cpu_uint_sip(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UintTimectl(pub u32);

impl UintTimectl {
    pub const fn uint_sampling_mode(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_uint_sampling_mode(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn uint_counter_overflow(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_uint_counter_overflow(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn uint_timerint_pending(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_uint_timerint_pending(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn uint_timerint_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_uint_timerint_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn uint_counter_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_uint_counter_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UintUtimeL(pub u32);

impl UintUtimeL {
    pub const fn cpu_uint_utime_l(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_cpu_uint_utime_l(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UintUtimeH(pub u32);

impl UintUtimeH {
    pub const fn cpu_uint_utime_h(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UintUtimecmpL(pub u32);

impl UintUtimecmpL {
    pub const fn cpu_uint_utimecmp_l(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_cpu_uint_utimecmp_l(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UintUtimecmpH(pub u32);

impl UintUtimecmpH {
    pub const fn cpu_uint_utimecmp_h(self) -> u32 { get(self.0, 0, 32) }
}

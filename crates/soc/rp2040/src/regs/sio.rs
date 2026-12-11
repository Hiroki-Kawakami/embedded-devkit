/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2040.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, W, get, set};

#[derive(Clone, Copy)]
pub struct Sio {
    address: usize,
}

impl Sio {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn cpuid(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn gpio_in(self) -> Reg<GpioIn, R> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn gpio_hi_in(self) -> Reg<GpioHiIn, R> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn gpio_out(self) -> Reg<GpioOut, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn gpio_out_set(self) -> Reg<GpioOutSet, W> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn gpio_out_clr(self) -> Reg<GpioOutClr, W> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn gpio_out_xor(self) -> Reg<GpioOutXor, W> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn gpio_oe(self) -> Reg<GpioOe, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn gpio_oe_set(self) -> Reg<GpioOeSet, W> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn gpio_oe_clr(self) -> Reg<GpioOeClr, W> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn gpio_oe_xor(self) -> Reg<GpioOeXor, W> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn gpio_hi_out(self) -> Reg<GpioHiOut, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn gpio_hi_out_set(self) -> Reg<GpioHiOutSet, W> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn gpio_hi_out_clr(self) -> Reg<GpioHiOutClr, W> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn gpio_hi_out_xor(self) -> Reg<GpioHiOutXor, W> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn gpio_hi_oe(self) -> Reg<GpioHiOe, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn gpio_hi_oe_set(self) -> Reg<GpioHiOeSet, W> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn gpio_hi_oe_clr(self) -> Reg<GpioHiOeClr, W> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn gpio_hi_oe_xor(self) -> Reg<GpioHiOeXor, W> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn fifo_st(self) -> Reg<FifoSt, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn fifo_wr(self) -> Reg<u32, W> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn fifo_rd(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn spinlock_st(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn div_udividend(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn div_udivisor(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn div_sdividend(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn div_sdivisor(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn div_quotient(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn div_remainder(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn div_csr(self) -> Reg<DivCsr, R> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn interp_accum0(self, n: usize) -> Reg<u32, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x80 + n * 0x40) } }
    pub const fn interp_accum1(self, n: usize) -> Reg<u32, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x84 + n * 0x40) } }
    pub const fn interp0_base(self, n: usize) -> Reg<u32, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x88 + n * 0x4) } }
    pub const fn interp_pop_lane0(self, n: usize) -> Reg<u32, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x94 + n * 0x40) } }
    pub const fn interp_pop_lane1(self, n: usize) -> Reg<u32, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x98 + n * 0x40) } }
    pub const fn interp_pop_full(self, n: usize) -> Reg<u32, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x9c + n * 0x40) } }
    pub const fn interp_peek_lane0(self, n: usize) -> Reg<u32, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0xa0 + n * 0x40) } }
    pub const fn interp_peek_lane1(self, n: usize) -> Reg<u32, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0xa4 + n * 0x40) } }
    pub const fn interp_peek_full(self, n: usize) -> Reg<u32, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0xa8 + n * 0x40) } }
    pub const fn interp0_ctrl_lane0(self) -> Reg<Interp0CtrlLane0, RW> { unsafe { Reg::new(self.address + 0xac) } }
    pub const fn interp_ctrl_lane1(self, n: usize) -> Reg<InterpCtrlLane1, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xb0 + n * 0x40) } }
    pub const fn interp_accum0_add(self, n: usize) -> Reg<InterpAccum0Add, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xb4 + n * 0x40) } }
    pub const fn interp_accum1_add(self, n: usize) -> Reg<InterpAccum1Add, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xb8 + n * 0x40) } }
    pub const fn interp_base_1and0(self, n: usize) -> Reg<u32, W> { assert!(n < 2); unsafe { Reg::new(self.address + 0xbc + n * 0x40) } }
    pub const fn interp1_base(self, n: usize) -> Reg<u32, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0xc8 + n * 0x4) } }
    pub const fn interp1_ctrl_lane0(self) -> Reg<Interp1CtrlLane0, RW> { unsafe { Reg::new(self.address + 0xec) } }
    pub const fn spinlock(self, n: usize) -> Reg<u32, RW> { assert!(n < 32); unsafe { Reg::new(self.address + 0x100 + n * 0x4) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioIn(pub u32);

impl GpioIn {
    pub const fn gpio_in(self) -> u32 { get(self.0, 0, 30) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioHiIn(pub u32);

impl GpioHiIn {
    pub const fn gpio_hi_in(self) -> u32 { get(self.0, 0, 6) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioOut(pub u32);

impl GpioOut {
    pub const fn gpio_out(self) -> u32 { get(self.0, 0, 30) }
    pub const fn set_gpio_out(&mut self, value: u32) { set(&mut self.0, 0, 30, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioOutSet(pub u32);

impl GpioOutSet {
    pub const fn set_gpio_out_set(&mut self, value: u32) { set(&mut self.0, 0, 30, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioOutClr(pub u32);

impl GpioOutClr {
    pub const fn set_gpio_out_clr(&mut self, value: u32) { set(&mut self.0, 0, 30, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioOutXor(pub u32);

impl GpioOutXor {
    pub const fn set_gpio_out_xor(&mut self, value: u32) { set(&mut self.0, 0, 30, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioOe(pub u32);

impl GpioOe {
    pub const fn gpio_oe(self) -> u32 { get(self.0, 0, 30) }
    pub const fn set_gpio_oe(&mut self, value: u32) { set(&mut self.0, 0, 30, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioOeSet(pub u32);

impl GpioOeSet {
    pub const fn set_gpio_oe_set(&mut self, value: u32) { set(&mut self.0, 0, 30, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioOeClr(pub u32);

impl GpioOeClr {
    pub const fn set_gpio_oe_clr(&mut self, value: u32) { set(&mut self.0, 0, 30, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioOeXor(pub u32);

impl GpioOeXor {
    pub const fn set_gpio_oe_xor(&mut self, value: u32) { set(&mut self.0, 0, 30, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioHiOut(pub u32);

impl GpioHiOut {
    pub const fn gpio_hi_out(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_gpio_hi_out(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioHiOutSet(pub u32);

impl GpioHiOutSet {
    pub const fn set_gpio_hi_out_set(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioHiOutClr(pub u32);

impl GpioHiOutClr {
    pub const fn set_gpio_hi_out_clr(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioHiOutXor(pub u32);

impl GpioHiOutXor {
    pub const fn set_gpio_hi_out_xor(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioHiOe(pub u32);

impl GpioHiOe {
    pub const fn gpio_hi_oe(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_gpio_hi_oe(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioHiOeSet(pub u32);

impl GpioHiOeSet {
    pub const fn set_gpio_hi_oe_set(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioHiOeClr(pub u32);

impl GpioHiOeClr {
    pub const fn set_gpio_hi_oe_clr(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioHiOeXor(pub u32);

impl GpioHiOeXor {
    pub const fn set_gpio_hi_oe_xor(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FifoSt(pub u32);

impl FifoSt {
    pub const fn vld(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn rdy(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn wof(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_wof(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn roe(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_roe(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DivCsr(pub u32);

impl DivCsr {
    pub const fn ready(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn dirty(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Interp0CtrlLane0(pub u32);

impl Interp0CtrlLane0 {
    pub const fn shift(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_shift(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn mask_lsb(self) -> u32 { get(self.0, 5, 5) }
    pub const fn set_mask_lsb(&mut self, value: u32) { set(&mut self.0, 5, 5, value) }
    pub const fn mask_msb(self) -> u32 { get(self.0, 10, 5) }
    pub const fn set_mask_msb(&mut self, value: u32) { set(&mut self.0, 10, 5, value) }
    pub const fn signed(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_signed(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn cross_input(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_cross_input(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn cross_result(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_cross_result(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn add_raw(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_add_raw(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn force_msb(self) -> u32 { get(self.0, 19, 2) }
    pub const fn set_force_msb(&mut self, value: u32) { set(&mut self.0, 19, 2, value) }
    pub const fn blend(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_blend(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn overf0(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn overf1(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn overf(self) -> bool { get(self.0, 25, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InterpCtrlLane1(pub u32);

impl InterpCtrlLane1 {
    pub const fn shift(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_shift(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn mask_lsb(self) -> u32 { get(self.0, 5, 5) }
    pub const fn set_mask_lsb(&mut self, value: u32) { set(&mut self.0, 5, 5, value) }
    pub const fn mask_msb(self) -> u32 { get(self.0, 10, 5) }
    pub const fn set_mask_msb(&mut self, value: u32) { set(&mut self.0, 10, 5, value) }
    pub const fn signed(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_signed(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn cross_input(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_cross_input(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn cross_result(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_cross_result(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn add_raw(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_add_raw(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn force_msb(self) -> u32 { get(self.0, 19, 2) }
    pub const fn set_force_msb(&mut self, value: u32) { set(&mut self.0, 19, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InterpAccum0Add(pub u32);

impl InterpAccum0Add {
    pub const fn interp_accum0_add(self) -> u32 { get(self.0, 0, 24) }
    pub const fn set_interp_accum0_add(&mut self, value: u32) { set(&mut self.0, 0, 24, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InterpAccum1Add(pub u32);

impl InterpAccum1Add {
    pub const fn interp_accum1_add(self) -> u32 { get(self.0, 0, 24) }
    pub const fn set_interp_accum1_add(&mut self, value: u32) { set(&mut self.0, 0, 24, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Interp1CtrlLane0(pub u32);

impl Interp1CtrlLane0 {
    pub const fn shift(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_shift(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn mask_lsb(self) -> u32 { get(self.0, 5, 5) }
    pub const fn set_mask_lsb(&mut self, value: u32) { set(&mut self.0, 5, 5, value) }
    pub const fn mask_msb(self) -> u32 { get(self.0, 10, 5) }
    pub const fn set_mask_msb(&mut self, value: u32) { set(&mut self.0, 10, 5, value) }
    pub const fn signed(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_signed(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn cross_input(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_cross_input(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn cross_result(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_cross_result(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn add_raw(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_add_raw(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn force_msb(self) -> u32 { get(self.0, 19, 2) }
    pub const fn set_force_msb(&mut self, value: u32) { set(&mut self.0, 19, 2, value) }
    pub const fn clamp(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_clamp(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn overf0(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn overf1(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn overf(self) -> bool { get(self.0, 25, 1) != 0 }
}

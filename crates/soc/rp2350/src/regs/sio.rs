/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, W, get, set};

#[derive(Clone, Copy)]
pub struct Sio {
    address: usize,
}

impl Sio {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn cpuid(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn gpio_in(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn gpio_hi_in(self) -> Reg<GpioHiIn, R> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn gpio_out(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn gpio_hi_out(self) -> Reg<GpioHiOut, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn gpio_out_set(self) -> Reg<u32, W> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn gpio_hi_out_set(self) -> Reg<GpioHiOutSet, W> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn gpio_out_clr(self) -> Reg<u32, W> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn gpio_hi_out_clr(self) -> Reg<GpioHiOutClr, W> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn gpio_out_xor(self) -> Reg<u32, W> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn gpio_hi_out_xor(self) -> Reg<GpioHiOutXor, W> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn gpio_oe(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn gpio_hi_oe(self) -> Reg<GpioHiOe, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn gpio_oe_set(self) -> Reg<u32, W> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn gpio_hi_oe_set(self) -> Reg<GpioHiOeSet, W> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn gpio_oe_clr(self) -> Reg<u32, W> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn gpio_hi_oe_clr(self) -> Reg<GpioHiOeClr, W> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn gpio_oe_xor(self) -> Reg<u32, W> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn gpio_hi_oe_xor(self) -> Reg<GpioHiOeXor, W> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn fifo_st(self) -> Reg<FifoSt, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn fifo_wr(self) -> Reg<u32, W> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn fifo_rd(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn spinlock_st(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x5c) } }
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
    pub const fn doorbell_out_set(self) -> Reg<DoorbellOutSet, RW> { unsafe { Reg::new(self.address + 0x180) } }
    pub const fn doorbell_out_clr(self) -> Reg<DoorbellOutClr, RW> { unsafe { Reg::new(self.address + 0x184) } }
    pub const fn doorbell_in_set(self) -> Reg<DoorbellInSet, RW> { unsafe { Reg::new(self.address + 0x188) } }
    pub const fn doorbell_in_clr(self) -> Reg<DoorbellInClr, RW> { unsafe { Reg::new(self.address + 0x18c) } }
    pub const fn peri_nonsec(self) -> Reg<PeriNonsec, RW> { unsafe { Reg::new(self.address + 0x190) } }
    pub const fn riscv_softirq(self) -> Reg<RiscvSoftirq, RW> { unsafe { Reg::new(self.address + 0x1a0) } }
    pub const fn mtime_ctrl(self) -> Reg<MtimeCtrl, RW> { unsafe { Reg::new(self.address + 0x1a4) } }
    pub const fn mtime(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x1b0) } }
    pub const fn mtimeh(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x1b4) } }
    pub const fn mtimecmp(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x1b8) } }
    pub const fn mtimecmph(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x1bc) } }
    pub const fn tmds_ctrl(self) -> Reg<TmdsCtrl, RW> { unsafe { Reg::new(self.address + 0x1c0) } }
    pub const fn tmds_wdata(self) -> Reg<u32, W> { unsafe { Reg::new(self.address + 0x1c4) } }
    pub const fn tmds_peek_single(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x1c8) } }
    pub const fn tmds_pop_single(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x1cc) } }
    pub const fn tmds_peek_double_l(self, n: usize) -> Reg<u32, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x1d0 + n * 0x8) } }
    pub const fn tmds_pop_double_l(self, n: usize) -> Reg<u32, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x1d4 + n * 0x8) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioHiIn(pub u32);

impl GpioHiIn {
    pub const fn gpio(self) -> u32 { get(self.0, 0, 16) }
    pub const fn usb_dp(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn usb_dm(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn qspi_sck(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn qspi_csn(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn qspi_sd(self) -> u32 { get(self.0, 28, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioHiOut(pub u32);

impl GpioHiOut {
    pub const fn gpio(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_gpio(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn usb_dp(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_usb_dp(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn usb_dm(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_usb_dm(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn qspi_sck(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_qspi_sck(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn qspi_csn(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_qspi_csn(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn qspi_sd(self) -> u32 { get(self.0, 28, 4) }
    pub const fn set_qspi_sd(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioHiOutSet(pub u32);

impl GpioHiOutSet {
    pub const fn set_gpio(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn set_usb_dp(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_usb_dm(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_qspi_sck(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_qspi_csn(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_qspi_sd(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioHiOutClr(pub u32);

impl GpioHiOutClr {
    pub const fn set_gpio(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn set_usb_dp(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_usb_dm(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_qspi_sck(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_qspi_csn(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_qspi_sd(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioHiOutXor(pub u32);

impl GpioHiOutXor {
    pub const fn set_gpio(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn set_usb_dp(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_usb_dm(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_qspi_sck(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_qspi_csn(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_qspi_sd(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioHiOe(pub u32);

impl GpioHiOe {
    pub const fn gpio(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_gpio(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn usb_dp(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_usb_dp(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn usb_dm(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_usb_dm(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn qspi_sck(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_qspi_sck(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn qspi_csn(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_qspi_csn(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn qspi_sd(self) -> u32 { get(self.0, 28, 4) }
    pub const fn set_qspi_sd(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioHiOeSet(pub u32);

impl GpioHiOeSet {
    pub const fn set_gpio(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn set_usb_dp(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_usb_dm(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_qspi_sck(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_qspi_csn(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_qspi_sd(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioHiOeClr(pub u32);

impl GpioHiOeClr {
    pub const fn set_gpio(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn set_usb_dp(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_usb_dm(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_qspi_sck(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_qspi_csn(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_qspi_sd(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioHiOeXor(pub u32);

impl GpioHiOeXor {
    pub const fn set_gpio(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn set_usb_dp(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_usb_dm(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_qspi_sck(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_qspi_csn(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_qspi_sd(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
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

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DoorbellOutSet(pub u32);

impl DoorbellOutSet {
    pub const fn doorbell_out_set(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_doorbell_out_set(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DoorbellOutClr(pub u32);

impl DoorbellOutClr {
    pub const fn doorbell_out_clr(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_doorbell_out_clr(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DoorbellInSet(pub u32);

impl DoorbellInSet {
    pub const fn doorbell_in_set(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_doorbell_in_set(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DoorbellInClr(pub u32);

impl DoorbellInClr {
    pub const fn doorbell_in_clr(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_doorbell_in_clr(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PeriNonsec(pub u32);

impl PeriNonsec {
    pub const fn interp0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_interp0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn interp1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_interp1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn tmds(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_tmds(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RiscvSoftirq(pub u32);

impl RiscvSoftirq {
    pub const fn core0_set(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_core0_set(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn core1_set(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_core1_set(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn core0_clr(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_core0_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn core1_clr(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_core1_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MtimeCtrl(pub u32);

impl MtimeCtrl {
    pub const fn en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn fullspeed(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_fullspeed(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn dbgpause_core0(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_dbgpause_core0(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn dbgpause_core1(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_dbgpause_core1(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TmdsCtrl(pub u32);

impl TmdsCtrl {
    pub const fn l0_rot(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_l0_rot(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn l1_rot(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_l1_rot(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn l2_rot(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_l2_rot(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn l0_nbits(self) -> u32 { get(self.0, 12, 3) }
    pub const fn set_l0_nbits(&mut self, value: u32) { set(&mut self.0, 12, 3, value) }
    pub const fn l1_nbits(self) -> u32 { get(self.0, 15, 3) }
    pub const fn set_l1_nbits(&mut self, value: u32) { set(&mut self.0, 15, 3, value) }
    pub const fn l2_nbits(self) -> u32 { get(self.0, 18, 3) }
    pub const fn set_l2_nbits(&mut self, value: u32) { set(&mut self.0, 18, 3, value) }
    pub const fn interleave(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_interleave(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn pix_shift(self) -> u32 { get(self.0, 24, 3) }
    pub const fn set_pix_shift(&mut self, value: u32) { set(&mut self.0, 24, 3, value) }
    pub const fn pix2_noshift(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_pix2_noshift(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn clear_balance(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_clear_balance(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

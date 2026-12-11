/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Pwm {
    address: usize,
}

impl Pwm {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn ch_csr(self, n: usize) -> Reg<ChCsr, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x0 + n * 0x14) } }
    pub const fn ch_div(self, n: usize) -> Reg<ChDiv, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x4 + n * 0x14) } }
    pub const fn ch_ctr(self, n: usize) -> Reg<ChCtr, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x8 + n * 0x14) } }
    pub const fn ch_cc(self, n: usize) -> Reg<ChCc, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0xc + n * 0x14) } }
    pub const fn ch_top(self, n: usize) -> Reg<ChTop, RW> { assert!(n < 12); unsafe { Reg::new(self.address + 0x10 + n * 0x14) } }
    pub const fn en(self) -> Reg<En, RW> { unsafe { Reg::new(self.address + 0xf0) } }
    pub const fn intr(self) -> Reg<Intr, RW> { unsafe { Reg::new(self.address + 0xf4) } }
    pub const fn irq_inte(self, n: usize) -> Reg<IrqInte, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xf8 + n * 0xc) } }
    pub const fn irq_intf(self, n: usize) -> Reg<IrqIntf, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xfc + n * 0xc) } }
    pub const fn irq_ints(self, n: usize) -> Reg<IrqInts, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x100 + n * 0xc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChCsr(pub u32);

impl ChCsr {
    pub const fn en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ph_correct(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ph_correct(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn a_inv(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_a_inv(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn b_inv(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_b_inv(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn divmode(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_divmode(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn ph_ret(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ph_ret(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ph_adv(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ph_adv(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChDiv(pub u32);

impl ChDiv {
    pub const fn frac(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_frac(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn int(self) -> u32 { get(self.0, 4, 8) }
    pub const fn set_int(&mut self, value: u32) { set(&mut self.0, 4, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChCtr(pub u32);

impl ChCtr {
    pub const fn ch_ctr(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_ch_ctr(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChCc(pub u32);

impl ChCc {
    pub const fn a(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_a(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn b(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_b(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChTop(pub u32);

impl ChTop {
    pub const fn ch_top(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_ch_top(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct En(pub u32);

impl En {
    pub const fn ch0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ch2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ch3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ch3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ch4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ch4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ch5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ch5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ch6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ch6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ch7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ch7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ch8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ch8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ch9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ch9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ch10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ch10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ch11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ch11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr(pub u32);

impl Intr {
    pub const fn ch0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ch2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ch3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ch3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ch4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ch4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ch5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ch5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ch6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ch6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ch7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ch7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ch8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ch8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ch9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ch9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ch10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ch10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ch11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ch11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqInte(pub u32);

impl IrqInte {
    pub const fn ch0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ch2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ch3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ch3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ch4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ch4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ch5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ch5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ch6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ch6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ch7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ch7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ch8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ch8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ch9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ch9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ch10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ch10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ch11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ch11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqIntf(pub u32);

impl IrqIntf {
    pub const fn ch0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ch0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ch1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_ch1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ch2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_ch2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn ch3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_ch3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn ch4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_ch4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ch5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ch5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn ch6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ch6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ch7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ch7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ch8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ch8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ch9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ch9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ch10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ch10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ch11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ch11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqInts(pub u32);

impl IrqInts {
    pub const fn ch0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn ch1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn ch2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn ch3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn ch4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn ch5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn ch6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn ch7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn ch8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn ch9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn ch10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn ch11(self) -> bool { get(self.0, 11, 1) != 0 }
}

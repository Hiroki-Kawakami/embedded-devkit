/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, W, get, set};

#[derive(Clone, Copy)]
pub struct Pio {
    address: usize,
}

impl Pio {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn ctrl(self) -> Reg<Ctrl, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn fstat(self) -> Reg<Fstat, R> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn fdebug(self) -> Reg<Fdebug, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn flevel(self) -> Reg<Flevel, R> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn txf(self, n: usize) -> Reg<u32, W> { assert!(n < 4); unsafe { Reg::new(self.address + 0x10 + n * 0x4) } }
    pub const fn rxf(self, n: usize) -> Reg<u32, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x20 + n * 0x4) } }
    pub const fn irq(self) -> Reg<Irq, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn irq_force(self) -> Reg<IrqForce, W> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn input_sync_bypass(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn dbg_padout(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn dbg_padoe(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn dbg_cfginfo(self) -> Reg<DbgCfginfo, R> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn instr_mem(self, n: usize) -> Reg<InstrMem, W> { assert!(n < 32); unsafe { Reg::new(self.address + 0x48 + n * 0x4) } }
    pub const fn sm_clkdiv(self, n: usize) -> Reg<SmClkdiv, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0xc8 + n * 0x18) } }
    pub const fn sm_execctrl(self, n: usize) -> Reg<SmExecctrl, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0xcc + n * 0x18) } }
    pub const fn sm_shiftctrl(self, n: usize) -> Reg<SmShiftctrl, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0xd0 + n * 0x18) } }
    pub const fn sm_addr(self, n: usize) -> Reg<SmAddr, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0xd4 + n * 0x18) } }
    pub const fn sm_instr(self, n: usize) -> Reg<SmInstr, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0xd8 + n * 0x18) } }
    pub const fn sm_pinctrl(self, n: usize) -> Reg<SmPinctrl, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0xdc + n * 0x18) } }
    pub const fn rxf_putget0(self, n: usize) -> Reg<u32, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x128 + n * 0x10) } }
    pub const fn rxf_putget1(self, n: usize) -> Reg<u32, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x12c + n * 0x10) } }
    pub const fn rxf_putget2(self, n: usize) -> Reg<u32, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x130 + n * 0x10) } }
    pub const fn rxf_putget3(self, n: usize) -> Reg<u32, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x134 + n * 0x10) } }
    pub const fn gpiobase(self) -> Reg<Gpiobase, RW> { unsafe { Reg::new(self.address + 0x168) } }
    pub const fn intr(self) -> Reg<Intr, R> { unsafe { Reg::new(self.address + 0x16c) } }
    pub const fn irq_inte(self, n: usize) -> Reg<IrqInte, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x170 + n * 0xc) } }
    pub const fn irq_intf(self, n: usize) -> Reg<IrqIntf, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x174 + n * 0xc) } }
    pub const fn irq_ints(self, n: usize) -> Reg<IrqInts, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x178 + n * 0xc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctrl(pub u32);

impl Ctrl {
    pub const fn sm_enable(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_sm_enable(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn sm_restart(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_sm_restart(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn clkdiv_restart(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_clkdiv_restart(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn prev_pio_mask(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_prev_pio_mask(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn next_pio_mask(self) -> u32 { get(self.0, 20, 4) }
    pub const fn set_next_pio_mask(&mut self, value: u32) { set(&mut self.0, 20, 4, value) }
    pub const fn nextprev_sm_enable(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_nextprev_sm_enable(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn nextprev_sm_disable(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_nextprev_sm_disable(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn nextprev_clkdiv_restart(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_nextprev_clkdiv_restart(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Fstat(pub u32);

impl Fstat {
    pub const fn rxfull(self) -> u32 { get(self.0, 0, 4) }
    pub const fn rxempty(self) -> u32 { get(self.0, 8, 4) }
    pub const fn txfull(self) -> u32 { get(self.0, 16, 4) }
    pub const fn txempty(self) -> u32 { get(self.0, 24, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Fdebug(pub u32);

impl Fdebug {
    pub const fn rxstall(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_rxstall(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn rxunder(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_rxunder(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn txover(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_txover(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn txstall(self) -> u32 { get(self.0, 24, 4) }
    pub const fn set_txstall(&mut self, value: u32) { set(&mut self.0, 24, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Flevel(pub u32);

impl Flevel {
    pub const fn tx0(self) -> u32 { get(self.0, 0, 4) }
    pub const fn rx0(self) -> u32 { get(self.0, 4, 4) }
    pub const fn tx1(self) -> u32 { get(self.0, 8, 4) }
    pub const fn rx1(self) -> u32 { get(self.0, 12, 4) }
    pub const fn tx2(self) -> u32 { get(self.0, 16, 4) }
    pub const fn rx2(self) -> u32 { get(self.0, 20, 4) }
    pub const fn tx3(self) -> u32 { get(self.0, 24, 4) }
    pub const fn rx3(self) -> u32 { get(self.0, 28, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Irq(pub u32);

impl Irq {
    pub const fn irq(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_irq(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqForce(pub u32);

impl IrqForce {
    pub const fn set_irq_force(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DbgCfginfo(pub u32);

impl DbgCfginfo {
    pub const fn fifo_depth(self) -> u32 { get(self.0, 0, 6) }
    pub const fn sm_count(self) -> u32 { get(self.0, 8, 4) }
    pub const fn imem_size(self) -> u32 { get(self.0, 16, 6) }
    pub const fn version(self) -> u32 { get(self.0, 28, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InstrMem(pub u32);

impl InstrMem {
    pub const fn set_instr_mem(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SmClkdiv(pub u32);

impl SmClkdiv {
    pub const fn frac(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_frac(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn int(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_int(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SmExecctrl(pub u32);

impl SmExecctrl {
    pub const fn status_n(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_status_n(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn status_sel(self) -> u32 { get(self.0, 5, 2) }
    pub const fn set_status_sel(&mut self, value: u32) { set(&mut self.0, 5, 2, value) }
    pub const fn wrap_bottom(self) -> u32 { get(self.0, 7, 5) }
    pub const fn set_wrap_bottom(&mut self, value: u32) { set(&mut self.0, 7, 5, value) }
    pub const fn wrap_top(self) -> u32 { get(self.0, 12, 5) }
    pub const fn set_wrap_top(&mut self, value: u32) { set(&mut self.0, 12, 5, value) }
    pub const fn out_sticky(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_out_sticky(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn inline_out_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_inline_out_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn out_en_sel(self) -> u32 { get(self.0, 19, 5) }
    pub const fn set_out_en_sel(&mut self, value: u32) { set(&mut self.0, 19, 5, value) }
    pub const fn jmp_pin(self) -> u32 { get(self.0, 24, 5) }
    pub const fn set_jmp_pin(&mut self, value: u32) { set(&mut self.0, 24, 5, value) }
    pub const fn side_pindir(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_side_pindir(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn side_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_side_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn exec_stalled(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SmShiftctrl(pub u32);

impl SmShiftctrl {
    pub const fn in_count(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_in_count(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn fjoin_rx_get(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_fjoin_rx_get(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn fjoin_rx_put(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_fjoin_rx_put(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn autopush(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_autopush(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn autopull(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_autopull(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn in_shiftdir(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_in_shiftdir(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn out_shiftdir(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_out_shiftdir(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn push_thresh(self) -> u32 { get(self.0, 20, 5) }
    pub const fn set_push_thresh(&mut self, value: u32) { set(&mut self.0, 20, 5, value) }
    pub const fn pull_thresh(self) -> u32 { get(self.0, 25, 5) }
    pub const fn set_pull_thresh(&mut self, value: u32) { set(&mut self.0, 25, 5, value) }
    pub const fn fjoin_tx(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_fjoin_tx(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn fjoin_rx(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_fjoin_rx(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SmAddr(pub u32);

impl SmAddr {
    pub const fn sm_addr(self) -> u32 { get(self.0, 0, 5) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SmInstr(pub u32);

impl SmInstr {
    pub const fn sm_instr(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_sm_instr(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SmPinctrl(pub u32);

impl SmPinctrl {
    pub const fn out_base(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_out_base(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn set_base(self) -> u32 { get(self.0, 5, 5) }
    pub const fn set_set_base(&mut self, value: u32) { set(&mut self.0, 5, 5, value) }
    pub const fn sideset_base(self) -> u32 { get(self.0, 10, 5) }
    pub const fn set_sideset_base(&mut self, value: u32) { set(&mut self.0, 10, 5, value) }
    pub const fn in_base(self) -> u32 { get(self.0, 15, 5) }
    pub const fn set_in_base(&mut self, value: u32) { set(&mut self.0, 15, 5, value) }
    pub const fn out_count(self) -> u32 { get(self.0, 20, 6) }
    pub const fn set_out_count(&mut self, value: u32) { set(&mut self.0, 20, 6, value) }
    pub const fn set_count(self) -> u32 { get(self.0, 26, 3) }
    pub const fn set_set_count(&mut self, value: u32) { set(&mut self.0, 26, 3, value) }
    pub const fn sideset_count(self) -> u32 { get(self.0, 29, 3) }
    pub const fn set_sideset_count(&mut self, value: u32) { set(&mut self.0, 29, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Gpiobase(pub u32);

impl Gpiobase {
    pub const fn gpiobase(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_gpiobase(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr(pub u32);

impl Intr {
    pub const fn sm0_rxnempty(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn sm1_rxnempty(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn sm2_rxnempty(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn sm3_rxnempty(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn sm0_txnfull(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn sm1_txnfull(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn sm2_txnfull(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn sm3_txnfull(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn sm0(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn sm1(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn sm2(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn sm3(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn sm4(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn sm5(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn sm6(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn sm7(self) -> bool { get(self.0, 15, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqInte(pub u32);

impl IrqInte {
    pub const fn sm0_rxnempty(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_sm0_rxnempty(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn sm1_rxnempty(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sm1_rxnempty(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn sm2_rxnempty(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_sm2_rxnempty(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sm3_rxnempty(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sm3_rxnempty(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn sm0_txnfull(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_sm0_txnfull(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn sm1_txnfull(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_sm1_txnfull(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn sm2_txnfull(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_sm2_txnfull(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sm3_txnfull(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sm3_txnfull(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn sm0(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_sm0(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn sm1(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_sm1(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn sm2(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_sm2(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn sm3(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_sm3(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn sm4(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_sm4(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn sm5(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_sm5(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn sm6(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_sm6(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn sm7(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_sm7(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqIntf(pub u32);

impl IrqIntf {
    pub const fn sm0_rxnempty(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_sm0_rxnempty(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn sm1_rxnempty(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sm1_rxnempty(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn sm2_rxnempty(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_sm2_rxnempty(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn sm3_rxnempty(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sm3_rxnempty(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn sm0_txnfull(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_sm0_txnfull(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn sm1_txnfull(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_sm1_txnfull(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn sm2_txnfull(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_sm2_txnfull(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sm3_txnfull(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sm3_txnfull(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn sm0(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_sm0(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn sm1(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_sm1(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn sm2(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_sm2(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn sm3(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_sm3(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn sm4(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_sm4(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn sm5(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_sm5(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn sm6(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_sm6(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn sm7(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_sm7(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IrqInts(pub u32);

impl IrqInts {
    pub const fn sm0_rxnempty(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn sm1_rxnempty(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn sm2_rxnempty(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn sm3_rxnempty(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn sm0_txnfull(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn sm1_txnfull(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn sm2_txnfull(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn sm3_txnfull(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn sm0(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn sm1(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn sm2(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn sm3(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn sm4(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn sm5(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn sm6(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn sm7(self) -> bool { get(self.0, 15, 1) != 0 }
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The second GPIO matrix, of up to 57 pins and 256 input signals, whose
 * registers start 4 bytes later than those of the first.
 */

#[rustfmt::skip]
pub mod io_mux;
#[rustfmt::skip]
pub mod regs;

use devkit_core::reg::{RW, Reg};

const FUNC_IN_SEL_CFG: usize = 0x158;
const SIGNALS: usize = 256;

/// The header lacks the registers of some signals, so they are not an array
/// in `regs`.
pub(super) fn func_in_sel_cfg(gpio: regs::Gpio, signal: usize) -> Reg<regs::FuncInSelCfg, RW> {
    assert!(signal < SIGNALS);
    unsafe { Reg::new(gpio.bt_select().address() + FUNC_IN_SEL_CFG + signal * 4) }
}

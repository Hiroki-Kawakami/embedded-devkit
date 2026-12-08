/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The first GPIO matrix, of up to 35 pins and 125 input signals.
 */

#[rustfmt::skip]
pub mod io_mux;
#[rustfmt::skip]
pub mod regs;

use devkit_core::reg::{RW, Reg};

pub(super) fn func_in_sel_cfg(gpio: regs::Gpio, signal: usize) -> Reg<regs::FuncInSelCfg, RW> {
    gpio.func_in_sel_cfg(signal)
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the analog blocks, through the LP I2C master for them.
 */

use crate::regs::lp_i2c_ana_mst::{AnaConf, I2cCtrl};
use crate::regs::{LP_I2C_ANA_MST, LPPERI};

pub(crate) struct Block {
    id: u32,
    /// Its bit in ANA_CONF2, which routes the master to it.
    select: u32,
}

#[cfg(esp32p4_psram_type = "ap-hex")]
pub(crate) const MPLL: Block = Block { id: 0x63, select: 1 << 9 };
pub(crate) const CPLL: Block = Block { id: 0x67, select: 1 << 11 };
pub(crate) const BIAS: Block = Block { id: 0x6a, select: 1 << 12 };
pub(crate) const APLL: Block = Block { id: 0x6f, select: 1 << 8 };

const WRITE: u32 = 1 << 24;
const DATA_SHIFT: u32 = 16;

/// Runs `f` with the clock of the master on.
pub(crate) fn with<R>(f: impl FnOnce() -> R) -> R {
    LPPERI.clk_en().modify(|w| w.set_ck_en_lp_i2cmst(true));
    let out = f();
    LPPERI.clk_en().modify(|w| w.set_ck_en_lp_i2cmst(false));
    out
}

fn transfer(block: &Block, value: u32) -> u32 {
    LP_I2C_ANA_MST.ana_conf(2).write_value(AnaConf(0));
    LP_I2C_ANA_MST.ana_conf(1).write_value(AnaConf(0));
    LP_I2C_ANA_MST.ana_conf(2).write_value(AnaConf(block.select));
    let ctrl = LP_I2C_ANA_MST.i2c_ctrl(0);
    while ctrl.read().i2c_busy() {}
    ctrl.write_value(I2cCtrl(block.id | value));
    while ctrl.read().i2c_busy() {}
    ctrl.read().0
}

/// Only within `with`.
pub(crate) fn read(block: &Block, reg: u8) -> u8 {
    (transfer(block, (reg as u32) << 8) >> DATA_SHIFT) as u8
}

/// Only within `with`.
pub(crate) fn write(block: &Block, reg: u8, value: u8) {
    transfer(block, (reg as u32) << 8 | WRITE | (value as u32) << DATA_SHIFT);
}

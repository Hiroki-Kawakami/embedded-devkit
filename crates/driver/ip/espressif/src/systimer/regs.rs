/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the system timer that the driver uses, as
 * components/soc/esp32c6/register/soc/systimer_reg.h of ESP-IDF v6.1 describes them.
 */

use devkit_core::reg::{reg_block, reg_fields};

reg_block! {
    pub struct Systimer {
        0x0 conf: RW Conf,
        0x4 unit_op[2; 0x4]: RW UnitOp,
        0x1c target_hi[3; 0x8]: RW TargetHi,
        0x20 target_lo[3; 0x8]: RW TargetLo,
        0x34 target_conf[3; 0x4]: RW TargetConf,
        0x40 unit_value_hi[2; 0x8]: R UnitValueHi,
        0x44 unit_value_lo[2; 0x8]: R UnitValueLo,
        0x50 comp_load[3; 0x4]: W CompLoad,
        0x64 int_ena: RW Bits,
        0x68 int_raw: RW Bits,
        0x6c int_clr: W Bits,
    }
}

reg_fields! {
    pub struct Bits {}

    pub struct Conf {
        timer_unit0_work_en[30],
    }

    pub struct UnitOp {
        timer_unit_value_valid[29],
        timer_unit_update[30],
    }

    pub struct TargetHi {
        timer_target_hi[19:0],
    }

    pub struct TargetLo {
        timer_target_lo[31:0],
    }

    pub struct TargetConf {
        target_period_mode[30],
        target_timer_unit_sel[31],
    }

    pub struct UnitValueHi {
        timer_unit_value_hi[19:0],
    }

    pub struct UnitValueLo {
        timer_unit_value_lo[31:0],
    }

    pub struct CompLoad {
        timer_comp_load[0],
    }
}

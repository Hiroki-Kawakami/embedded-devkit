/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the second GPIO matrix that the driver uses, as
 * components/soc/esp32p4/register/hw_ver1/soc/gpio_reg.h of ESP-IDF v6.1
 * describes them.
 */

use devkit_core::reg::{reg_block, reg_fields};

reg_block! {
    pub struct Gpio {
        0x8 out_w1ts: W Bits,
        0xc out_w1tc: W Bits,
        0x14 out1_w1ts: W Bits,
        0x18 out1_w1tc: W Bits,
        0x24 enable_w1ts: W Bits,
        0x28 enable_w1tc: W Bits,
        0x30 enable1_w1ts: W Bits,
        0x34 enable1_w1tc: W Bits,
        0x3c r#in: R Bits,
        0x40 in1: R Bits,
        0x44 status: RW Bits,
        0x4c status_w1tc: W Bits,
        0x50 status1: RW Bits,
        0x58 status1_w1tc: W Bits,
        0x74 pin[57; 0x4]: RW Pin,
        // The header leaves out the registers of some signals.
        0x158 func_in_sel_cfg[256; 0x4]: RW FuncInSelCfg,
        0x558 func_out_sel_cfg[57; 0x4]: RW FuncOutSelCfg,
    }
}

reg_fields! {
    pub struct Bits {}

    pub struct Pin {
        pin_pad_driver[2],
        pin_int_type[9:7],
        pin_int_ena[17:13],
    }

    pub struct FuncInSelCfg {
        func_in_sel[5:0],
        sig_in_sel[7],
    }

    pub struct FuncOutSelCfg {
        func_out_sel[8:0],
    }
}

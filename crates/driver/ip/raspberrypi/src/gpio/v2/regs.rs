/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of IO_BANK0, PADS_BANK0 and the GPIOs of SIO that the driver
 * uses, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{reg_block, reg_fields};

pub use super::super::regs::{Bits, GpioCtrl};

reg_block! {
    pub struct IoBank {
        0x4 gpio_ctrl[48; 0x8]: RW GpioCtrl,
        0x230 intr[6; 0x4]: RW Bits,
        0x248 proc0_inte[6; 0x4]: RW Bits,
        0x278 proc0_ints[6; 0x4]: R Bits,
        0x290 proc1_inte[6; 0x4]: RW Bits,
        0x2c0 proc1_ints[6; 0x4]: R Bits,
    }

    pub struct Pads {
        0x4 gpio[48; 0x4]: RW Pad,
    }

    pub struct Sio {
        0x4 gpio_in[2; 0x4]: R u32,
        0x18 gpio_out_set[2; 0x4]: W u32,
        0x20 gpio_out_clr[2; 0x4]: W u32,
        0x38 gpio_oe_set[2; 0x4]: W u32,
        0x40 gpio_oe_clr[2; 0x4]: W u32,
    }
}

reg_fields! {
    pub struct Pad {
        pde[2],
        pue[3],
        ie[6],
        od[7],
        iso[8],
    }
}

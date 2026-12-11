/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the PLLs that the driver uses, as RP2040.svd and RP2350.svd
 * of pico-sdk 2.3.1 describe them.
 */

use devkit_core::reg::{reg_block, reg_fields};

reg_block! {
    pub struct Pll {
        0x0 cs: RW Cs,
        0x4 pwr: RW Pwr,
        0x8 fbdiv_int: RW FbdivInt,
        0xc prim: RW Prim,
    }
}

reg_fields! {
    pub struct Cs {
        refdiv[5:0],
        lock[31],
    }

    pub struct Pwr {
        pd[0],
        postdivpd[3],
        vcopd[5],
    }

    pub struct FbdivInt {
        fbdiv_int[11:0],
    }

    pub struct Prim {
        postdiv2[14:12],
        postdiv1[18:16],
    }
}

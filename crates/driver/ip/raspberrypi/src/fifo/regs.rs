/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the FIFOs of SIO, as RP2040.svd and RP2350.svd of pico-sdk
 * 2.3.1 describe them.
 */

use devkit_core::reg::{reg_block, reg_fields};

reg_block! {
    pub struct Fifo {
        0x50 fifo_st: RW FifoSt,
        0x54 fifo_wr: W u32,
        0x58 fifo_rd: R u32,
    }
}

reg_fields! {
    pub struct FifoSt {
        vld[0],
        rdy[1],
        wof[2],
        roe[3],
    }
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the crystal oscillator that the driver uses, as RP2040.svd
 * and RP2350.svd of pico-sdk 2.3.1 describe them.
 */

use devkit_core::reg::{reg_block, reg_fields};

reg_block! {
    pub struct Xosc {
        0x0 ctrl: RW Ctrl,
        0x4 status: R Status,
        0xc startup: RW Startup,
    }
}

reg_fields! {
    pub struct Ctrl {
        freq_range[11:0],
        enable[23:12],
    }

    pub struct Status {
        stable[31],
    }

    pub struct Startup {
        delay[13:0],
    }
}

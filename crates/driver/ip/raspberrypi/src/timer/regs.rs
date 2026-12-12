/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the timer that the driver uses, as RP2040.svd (`timer` v1)
 * and RP2350.svd (`timer` v2) of pico-sdk 2.3.1 describe them. In v2, two
 * registers come before the interrupt registers.
 */

use devkit::reg::{reg_block, reg_fields};

#[cfg(raspberrypi_timer = "v1")]
reg_block! {
    pub struct Timer {
        0x10 alarm[4; 0x4]: RW u32,
        0x20 armed: RW Bits,
        0x24 timerawh: R u32,
        0x28 timerawl: R u32,
        0x34 intr: RW Bits,
        0x38 inte: RW Bits,
    }
}

#[cfg(raspberrypi_timer = "v2")]
reg_block! {
    pub struct Timer {
        0x10 alarm[4; 0x4]: RW u32,
        0x20 armed: RW Bits,
        0x24 timerawh: R u32,
        0x28 timerawl: R u32,
        0x3c intr: RW Bits,
        0x40 inte: RW Bits,
    }
}

reg_fields! {
    pub struct Bits {}
}

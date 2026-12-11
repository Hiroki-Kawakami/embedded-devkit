/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The fields that both generations of IO_BANK0 have.
 */

use devkit_core::reg::reg_fields;

reg_fields! {
    pub struct GpioCtrl {
        funcsel[4:0],
    }

    pub struct Bits {}
}

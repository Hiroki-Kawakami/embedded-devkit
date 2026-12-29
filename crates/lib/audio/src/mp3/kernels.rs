/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The dot products and the window, on the vector unit of the chip where it has
 * one. Both versions return the same integers unless a sum overflows, which
 * those of the decoder do not.
 */

#[cfg_attr(devkit_soc = "esp32p4", path = "kernels/esp32p4.rs")]
#[cfg_attr(not(devkit_soc = "esp32p4"), path = "kernels/scalar.rs")]
mod unit;

pub(super) use unit::*;

/// `v` as `hi * 65536 + lo`, `lo` signed.
#[inline(always)]
pub(super) fn split(hi: &mut i16, lo: &mut i16, v: i32) {
    *hi = (v.wrapping_add(0x8000) >> 16) as i16;
    *lo = v as i16;
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::f32::consts::TAU;

use devkit::math::{atan2_fast, sin_cos_fast};

/// 0 for `x` below 0.
pub(crate) fn sqrt(x: f32) -> f32 {
    if x <= 0.0 { 0.0 } else { devkit::math::sqrt(x) }
}

/// Of a turn, clockwise from straight up on a screen whose y grows downward.
pub(crate) fn turns(dx: f32, dy: f32) -> f32 {
    // Not `-dy`, as the angle of (0, -0) is π.
    let t = atan2_fast(dx, 0.0 - dy) / TAU;
    if t < 0.0 { t + 1.0 } else { t }
}

/// `t` of a turn, clockwise from straight up on a screen whose y grows
/// downward, as the step `(dx, dy)` of length 1.
pub(crate) fn direction(t: f32) -> (f32, f32) {
    let (sin, cos) = sin_cos_fast((t - t as i32 as f32) * TAU);
    (sin, -cos)
}

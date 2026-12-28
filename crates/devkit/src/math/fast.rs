/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Approximations with instructions for `f32`. Without them, the precise
 * functions take less time than these would.
 */

use core::f32::consts::{FRAC_2_PI, FRAC_PI_2, LOG2_E, PI};

use super::edges::size;
use super::float::{negate_if, polynomial, power_of_2};
use super::round::nearest;
use super::{HAS_FPU, linked};

/// `atan2` within 0.00002, or 0.001 degrees. Both have to be finite.
#[inline]
pub fn atan2_fast(y: f32, x: f32) -> f32 {
    if !HAS_FPU {
        return linked::atan2(y, x);
    }
    let (size_x, size_y) = (size(x), size(y));
    let steep = size_y > size_x;
    let (short, long) = if steep { (size_x, size_y) } else { (size_y, size_x) };
    if long == 0 {
        return 0.0;
    }
    let t = f32::from_bits(short) / f32::from_bits(long);
    let angle = t * polynomial(t * t, [0.999_866_3, -0.330_304_46, 0.180_158_39, -0.085_155_35, 0.020_844_726]);
    let angle = if steep { FRAC_PI_2 - angle } else { angle };
    let angle = if x.is_sign_negative() { PI - angle } else { angle };
    angle.copysign(y)
}

/// `sin_cos` within 0.00002 for `x` up to 100, less precise beyond, and any
/// number from 2^31 on.
#[inline]
pub fn sin_cos_fast(x: f32) -> (f32, f32) {
    if !HAS_FPU {
        return linked::sin_cos(x);
    }
    let turns = x * FRAC_2_PI;
    let (quadrant, n) = nearest(turns);
    let y = turns - n;
    let s = y * y;
    let sin = y * polynomial(s, [1.570_794_1, -0.645_801_84, 0.077_955_045]);
    let cos = polynomial(s, [0.999_990_04, -1.232_980_4, 0.245_949_12]);
    let (sin, cos) = if quadrant & 1 == 0 { (sin, cos) } else { (cos, sin) };
    (negate_if(sin, quadrant & 2 != 0), negate_if(cos, quadrant.wrapping_add(1) & 2 != 0))
}

/// `sin` as precise as `sin_cos_fast`.
#[inline]
pub fn sin_fast(x: f32) -> f32 {
    if HAS_FPU { sin_cos_fast(x).0 } else { linked::sin(x) }
}

/// `cos` as precise as `sin_cos_fast`.
#[inline]
pub fn cos_fast(x: f32) -> f32 {
    if HAS_FPU { sin_cos_fast(x).1 } else { linked::cos(x) }
}

/// `exp2` within 0.01% of the result, which is 0 below 2^-126.
#[inline]
pub fn exp2_fast(x: f32) -> f32 {
    if !HAS_FPU {
        return linked::exp2(x);
    }
    let x = x.clamp(-126.5, 128.0);
    // Down to a whole number, except that a whole one may go down, too.
    let (exponent, n) = nearest(x - 0.5);
    polynomial(x - n, [0.999_925_2, 0.695_833_4, 0.226_067_42, 0.078_024_43]) * power_of_2(exponent)
}

/// `exp` within 0.01% of the result, which is 0 below 2^-126.
#[inline]
pub fn exp_fast(x: f32) -> f32 {
    if HAS_FPU { exp2_fast(x * LOG2_E) } else { linked::exp(x) }
}

/// `log2` within 0.00004, or 0.01% of the result if that is more precise. For
/// numbers from 2^-126 on.
#[inline]
pub fn log2_fast(x: f32) -> f32 {
    if !HAS_FPU {
        return linked::log2(x);
    }
    const SQRT_HALF: u32 = 0x3f35_04f3;
    let bits = x.to_bits().wrapping_sub(SQRT_HALF);
    let z = f32::from_bits((bits & 0x7f_ffff) + SQRT_HALF) - 1.0;
    let p = polynomial(z, [1.442_655_8, -0.720_461, 0.484_648_55, -0.392_489_1, 0.261_206_36]);
    (bits as i32 >> 23) as f32 + z * p
}

/// `powf` for numbers from 2^-126 on, within 0.01% of the result for `y` up to
/// 1, and `y` times that beyond.
#[inline]
pub fn powf_fast(x: f32, y: f32) -> f32 {
    if HAS_FPU { exp2_fast(y * log2_fast(x)) } else { linked::powf(x, y) }
}

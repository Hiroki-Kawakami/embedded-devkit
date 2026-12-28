/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The functions for CPUs with instructions for `f32`, a fused multiplication
 * and addition among them. What is rare is left to `edges`, after a comparison
 * of integers, as flags of the FPU take longer to get at.
 */

use core::f32::consts::{FRAC_1_SQRT_2, FRAC_2_PI, FRAC_PI_2, LN_2, LOG2_E, LOG10_2, LOG10_E, PI, SQRT_2};

use super::edges::{self, INFINITY, SMALL, TINY, is_below, is_within, size};
use super::round::{mul_add, nearest, sqrt};

/// Up to which the square neither overflows nor loses bits, nor does that of the
/// reciprocal.
const LARGE: f32 = (1u64 << 60) as f32;

/// Out of line, as a function that `edges` is inlined into saves the registers
/// for that on each call.
#[cold]
#[inline(never)]
fn rare<T>(f: impl FnOnce() -> T) -> T {
    f()
}

/// The coefficients are from the constant on.
#[inline(always)]
pub(super) fn polynomial<const N: usize>(x: f32, coefficients: [f32; N]) -> f32 {
    let mut sum = coefficients[N - 1];
    let mut i = N - 1;
    while i > 0 {
        i -= 1;
        sum = mul_add(sum, x, coefficients[i]);
    }
    sum
}

/// Up to which `quadrant` is precise.
const NEAR: f32 = 50_000.0;

/// The multiple of π/2 that is nearest to `x`, modulo 4, and what `x` is beyond
/// it.
#[inline(always)]
fn quadrant(x: f32) -> (u32, f32) {
    let (quadrant, n) = nearest(x * FRAC_2_PI);
    let r = mul_add(n, -1.570_796_4, x);
    let r = mul_add(n, 4.371_139e-8, r);
    (quadrant as u32, mul_add(n, 1.715_124_5e-15, r))
}

/// For `r` up to π/4.
#[inline(always)]
fn sin_near(r: f32) -> f32 {
    let s = r * r;
    mul_add(r * s, polynomial(s, [-0.166_666_55, 0.008_332_189, -0.000_195_182_83]), r)
}

/// For `r` up to π/4.
#[inline(always)]
fn cos_near(r: f32) -> f32 {
    let s = r * r;
    mul_add(s, polynomial(s, [-0.5, 0.041_666_647, -0.001_388_735_5, 2.443_701_8e-5]), 1.0)
}

#[inline(always)]
pub(super) fn negate_if(x: f32, negate: bool) -> f32 {
    if negate { -x } else { x }
}

#[inline]
pub(super) fn sin(x: f32) -> f32 {
    if !is_within(size(x), SMALL, NEAR) {
        return rare(move || edges::sin(x));
    }
    let (quadrant, r) = quadrant(x);
    negate_if(if quadrant & 1 == 0 { sin_near(r) } else { cos_near(r) }, quadrant & 2 != 0)
}

#[inline]
pub(super) fn cos(x: f32) -> f32 {
    if !is_below(x, NEAR) {
        return rare(move || edges::cos(x));
    }
    let (quadrant, r) = quadrant(x);
    negate_if(if quadrant & 1 == 0 { cos_near(r) } else { sin_near(r) }, quadrant.wrapping_add(1) & 2 != 0)
}

#[inline]
pub(super) fn sin_cos(x: f32) -> (f32, f32) {
    if !is_within(size(x), SMALL, NEAR) {
        return rare(move || edges::sin_cos(x));
    }
    let (quadrant, r) = quadrant(x);
    let (sin, cos) = (sin_near(r), cos_near(r));
    let (sin, cos) = if quadrant & 1 == 0 { (sin, cos) } else { (cos, sin) };
    (negate_if(sin, quadrant & 2 != 0), negate_if(cos, quadrant.wrapping_add(1) & 2 != 0))
}

#[inline]
pub(super) fn tan(x: f32) -> f32 {
    if !is_within(size(x), SMALL, NEAR) {
        return rare(move || edges::tan(x));
    }
    let (quadrant, n) = nearest(x * FRAC_2_PI);
    let coarse = mul_add(n, -1.570_796_4, x);
    let fine = n * 4.371_139e-8;
    let r = coarse + fine;
    // What rounding `r` left, as the error of 1 / t would add to it.
    let rest = coarse - r + fine + mul_add(n, 1.715_124_5e-15, mul_add(n, 4.371_139e-8, -fine));
    let s = r * r;
    let p = polynomial(
        s,
        [0.333_333_52, 0.133_325_89, 0.054_068, 0.021_242_058, 0.010_936_423, -3.440_754_4e-5, 0.004_435_917_5],
    );
    let beyond = mul_add(r * s, p, rest);
    let t = r + beyond;
    if quadrant & 1 == 0 {
        return t;
    }
    let inverse = -1.0 / t;
    // The errors of `t` and of the division.
    let error = mul_add(inverse, r - t + beyond, mul_add(inverse, t, 1.0));
    mul_add(inverse, error, inverse)
}

/// (asin(r) - r) / r^3 of r^2, for `r` up to 1/2.
#[inline(always)]
fn asin_excess(s: f32) -> f32 {
    polynomial(s, [0.166_667_52, 0.074_953_064, 0.045_469_76, 0.024_180_876, 0.042_166_185])
}

#[inline]
pub(super) fn asin(x: f32) -> f32 {
    if !is_within(size(x), SMALL, 1.0) {
        return rare(move || edges::asin(x));
    }
    if is_below(x, 0.5) {
        let s = x * x;
        return mul_add(x * s, asin_excess(s), x);
    }
    // π/2 - 2 asin(√((1 - |x|) / 2))
    let s = mul_add(x.abs(), -0.5, 0.5);
    let r = sqrt(s);
    let coarse = mul_add(r, -2.0, FRAC_PI_2);
    // What rounding left of it, too.
    let rest = mul_add(r, -2.0, FRAC_PI_2 - coarse) - 4.371_139e-8;
    (coarse + mul_add(-2.0 * r * s, asin_excess(s), rest)).copysign(x)
}

#[inline]
pub(super) fn acos(x: f32) -> f32 {
    if !is_below(x, 1.0) {
        return rare(move || edges::acos(x));
    }
    if is_below(x, 0.5) {
        let s = x * x;
        return FRAC_PI_2 - x - mul_add(x * s, asin_excess(s), 4.371_139e-8);
    }
    let s = mul_add(x.abs(), -0.5, 0.5);
    let r = sqrt(s);
    if x.is_sign_positive() {
        return 2.0 * mul_add(r * s, asin_excess(s), r);
    }
    mul_add(r, -2.0, PI) - mul_add(2.0 * r * s, asin_excess(s), 8.742_278e-8)
}

#[inline]
pub(super) fn atan2(y: f32, x: f32) -> f32 {
    let (size_x, size_y) = (size(x), size(y));
    let steep = size_y > size_x;
    let (short, long) = if steep { (size_x, size_y) } else { (size_y, size_x) };
    if long.wrapping_sub(1) >= INFINITY - 1 {
        return rare(move || edges::atan2(y, x));
    }
    let t = f32::from_bits(short) / f32::from_bits(long);
    let s = t * t;
    let p = polynomial(
        s,
        [
            -0.333_331_67, 0.199_941_37, -0.142_142_1, 0.106_789_46, -0.075_805_93, 0.043_553_742, -0.016_581_317,
            0.002_974_624_8,
        ],
    );
    let angle = mul_add(t * s, p, t);
    let angle = if steep { FRAC_PI_2 - (angle + 4.371_139e-8) } else { angle };
    let angle = if x.is_sign_negative() { PI - (angle + 8.742_278e-8) } else { angle };
    angle.copysign(y)
}

/// Up to which the powers of e are neither infinite nor below 2^-126.
const MOST_EXPONENT: f32 = 87.0;

/// 2^n, for `n` from -126 to 127; 0 for -127, and an infinity for 128.
#[inline(always)]
pub(super) fn power_of_2(n: i32) -> f32 {
    f32::from_bits(((n + 127) as u32) << 23)
}

/// (e^r - 1 - r) / r^2, for `r` up to ln 2 / 2.
#[inline(always)]
fn power_excess(r: f32) -> f32 {
    polynomial(r, [0.5, 0.166_665_17, 0.041_666_2, 0.008_369_073, 0.001_395_091])
}

/// `n` and `t`, where 2^n (1 + t) is e to the power of `x`.
#[inline(always)]
fn power(x: f32) -> (i32, f32) {
    let (exponent, n) = nearest(x * LOG2_E);
    let r = mul_add(n, 1.904_654_2e-9, mul_add(n, -LN_2, x));
    (exponent, mul_add(r * r, power_excess(r), r))
}

/// `x * 2^n`, where both have the exponent of a number from 2^-126 on.
#[inline(always)]
fn scale(x: f32, n: i32) -> f32 {
    f32::from_bits(x.to_bits().wrapping_add((n as u32) << 23))
}

#[inline]
pub(super) fn exp(x: f32) -> f32 {
    if !is_below(x, MOST_EXPONENT) {
        return rare(move || edges::exp(x));
    }
    let (n, t) = power(x);
    scale(1.0 + t, n)
}

#[inline]
pub(super) fn exp2(x: f32) -> f32 {
    if !is_below(x, 126.0) {
        return rare(move || edges::exp2(x));
    }
    let (exponent, n) = nearest(x);
    let p = polynomial(
        x - n,
        [1.0, LN_2, 0.240_226_5, 0.055_503_565, 0.009_617_995, 0.001_339_121, 0.000_154_838_94],
    );
    scale(p, exponent)
}

#[inline]
pub(super) fn exp_m1(x: f32) -> f32 {
    if !is_within(size(x), TINY, MOST_EXPONENT) {
        return rare(move || edges::exp_m1(x));
    }
    let (n, t) = power(x);
    let whole = power_of_2(n);
    mul_add(whole, t, whole - 1.0)
}

/// Half of e to the power of `x`, as a power of 2 and the rest, and a quarter of
/// the reciprocal of that half.
#[inline(always)]
fn half_powers(x: f32) -> (f32, f32, f32) {
    let (n, t) = power(x);
    let half = power_of_2(n - 1);
    (half, half * t, 0.25 / mul_add(half, t, half))
}

#[inline]
pub(super) fn sinh(x: f32) -> f32 {
    if !is_within(size(x), SMALL, MOST_EXPONENT) {
        return rare(move || edges::sinh(x));
    }
    if is_below(x, 1.0) {
        let s = x * x;
        return mul_add(x * s, polynomial(s, [0.166_667_16, 0.008_330_271, 0.000_203_732_98]), x);
    }
    let (half, rest, inverse) = half_powers(x.abs());
    (half + (rest - inverse)).copysign(x)
}

#[inline]
pub(super) fn cosh(x: f32) -> f32 {
    if !is_below(x, MOST_EXPONENT) {
        return rare(move || edges::cosh(x));
    }
    let (half, rest, inverse) = half_powers(x.abs());
    half + (rest + inverse)
}

#[inline]
pub(super) fn tanh(x: f32) -> f32 {
    // Beyond 9, it is 1.
    if !is_within(size(x), SMALL, 9.0) {
        return rare(move || edges::tanh(x));
    }
    if is_below(x, 0.625) {
        let s = x * x;
        let p = polynomial(s, [-0.333_332_8, 0.133_314_06, -0.053_736_515, 0.020_628_182, -0.005_692_329_3]);
        return mul_add(x * s, p, x);
    }
    let (n, t) = power(2.0 * x.abs());
    (1.0 - 2.0 / (1.0 + scale(1.0 + t, n))).copysign(x)
}

/// `e` and `z`, where `x` is 2^e (1 + z), with `z` from √½ - 1 to √2 - 1. For
/// numbers from 2^-126 on.
#[inline(always)]
fn split(x: f32) -> (i32, f32) {
    const SQRT_HALF: u32 = 0x3f35_04f3;
    let bits = x.to_bits().wrapping_sub(SQRT_HALF);
    (bits as i32 >> 23, f32::from_bits((bits & 0x7f_ffff) + SQRT_HALF) - 1.0)
}

/// ln(1 + z) - z.
#[inline(always)]
fn logarithm_excess(z: f32) -> f32 {
    // ln(1 + z) is 2 atanh(s), and 2 s is z - z^2 / 2 + s z^2 / 2.
    let s = z / (2.0 + z);
    let s2 = s * s;
    let half = 0.5 * z * z;
    let p = polynomial(s2, [0.666_667_8, 0.399_774_43, 0.298_745_83]);
    mul_add(s, mul_add(s2, p, half), -half)
}

/// e ln 2 + z + excess
#[inline(always)]
fn logarithm(e: i32, z: f32, excess: f32) -> f32 {
    let e = e as f32;
    mul_add(e, LN_2, z + mul_add(e, -1.904_654_2e-9, excess))
}

/// Whether `x` is from 2^-126 on, and finite.
#[inline(always)]
fn has_logarithm(x: f32) -> bool {
    is_within(x.to_bits(), f32::MIN_POSITIVE, f32::INFINITY)
}

#[inline]
pub(super) fn ln(x: f32) -> f32 {
    if !has_logarithm(x) {
        return rare(move || edges::ln(x));
    }
    let (e, z) = split(x);
    logarithm(e, z, logarithm_excess(z))
}

#[inline]
pub(super) fn log2(x: f32) -> f32 {
    if !has_logarithm(x) {
        return rare(move || edges::log2(x));
    }
    let (e, z) = split(x);
    // log2(e) - 1 is exact enough to add z itself.
    e as f32 + (z + mul_add(z, 0.442_695_05, logarithm_excess(z) * LOG2_E))
}

#[inline]
pub(super) fn log10(x: f32) -> f32 {
    if !has_logarithm(x) {
        return rare(move || edges::log10(x));
    }
    let (e, z) = split(x);
    let e = e as f32;
    let rest = mul_add(e, -1.432_098_9e-8, logarithm_excess(z) * LOG10_E);
    mul_add(e, LOG10_2, mul_add(z, LOG10_E, rest))
}

/// ln(x + below), where `below` is less than the last bit of `x`, for numbers
/// from √2 on or up to √½.
#[inline(always)]
fn ln_of_sum(x: f32, below: f32) -> f32 {
    let (e, z) = split(x);
    // below / x, about.
    let relative = below * power_of_2(-e);
    logarithm(e, z, logarithm_excess(z) + mul_add(-relative, z, relative))
}

#[inline]
pub(super) fn ln_1p(x: f32) -> f32 {
    let sum = 1.0 + x;
    if is_within(sum.to_bits(), FRAC_1_SQRT_2, SQRT_2) {
        return x + logarithm_excess(x);
    }
    if !is_within(sum.to_bits(), TINY, LARGE) {
        return rare(move || edges::ln_1p(x));
    }
    ln_of_sum(sum, x - (sum - 1.0))
}

#[inline]
pub(super) fn asinh(x: f32) -> f32 {
    if !is_within(size(x), SMALL, LARGE) {
        return rare(move || edges::asinh(x));
    }
    let a = x.abs();
    let s = x * x;
    if is_below(x, 1.0) {
        let p = polynomial(
            s,
            [
                -0.166_666_6, 0.074_997_045, -0.044_599_187, 0.030_059_872, -0.020_988_045, 0.013_573_863,
                -0.007_006_963_2, 0.002_389_485_5, -0.000_385_886_17,
            ],
        );
        return mul_add(x * s, p, x);
    }
    let root = sqrt(mul_add(a, a, 1.0));
    let sum = a + root;
    ln_of_sum(sum, a - (sum - root)).copysign(x)
}

#[inline]
pub(super) fn acosh(x: f32) -> f32 {
    if !is_within(x.to_bits(), 1.0, LARGE) {
        return rare(move || edges::acosh(x));
    }
    let t = x - 1.0;
    let root = sqrt(mul_add(t, t, 2.0 * t));
    // ln(1 + y), where y is `t + root`.
    let y = t + root;
    let below = t - (y - root);
    let sum = 1.0 + y;
    if is_within(sum.to_bits(), FRAC_1_SQRT_2, SQRT_2) {
        return y + mul_add(-below, y, logarithm_excess(y) + below);
    }
    ln_of_sum(sum, y - (sum - 1.0) + below)
}

#[inline]
pub(super) fn atanh(x: f32) -> f32 {
    if !is_within(size(x), SMALL, 1.0) {
        return rare(move || edges::atanh(x));
    }
    if is_below(x, 0.5) {
        let s = x * x;
        let p = polynomial(
            s,
            [0.333_333_02, 0.200_024_55, 0.142_237_44, 0.118_168_004, 0.051_586_922, 0.176_404_97],
        );
        return mul_add(x * s, p, x);
    }
    // With 2^-e d as 1 - |x|, it is atanh((1 + |x| - d) / (1 + |x| + d)) + e ln 2 / 2.
    const LEAST: u32 = 1.25f32.to_bits();
    let above = 1.0 + x.abs();
    let bits = (1.0 - x.abs()).to_bits().wrapping_sub(LEAST);
    let d = f32::from_bits((bits & 0x7f_ffff) + LEAST);
    let e = -(bits as i32 >> 23) as f32;
    let r = (above - d) / (above + d);
    let s = r * r;
    let p = polynomial(s, [0.333_338_26, 0.199_508_8, 0.156_621_9]);
    let small = mul_add(e, -9.523_271e-10, r * s * p);
    mul_add(e, 0.5 * LN_2, r + small).copysign(x)
}

#[inline]
pub(super) fn cbrt(x: f32) -> f32 {
    if !is_within(size(x), f32::MIN_POSITIVE, f32::INFINITY) {
        return rare(move || edges::cbrt(x));
    }
    let a = x.abs();
    // About a^(-1/3), within 4% and then 0.2%.
    let y = f32::from_bits(0x548c_2b4b - size(x) / 3);
    let cube = a * y * y * y;
    let y = y * mul_add(cube, mul_add(cube, 0.509_381_8, -1.250_952_4), 1.752_319_7);
    let root = a * y * y;
    let error = mul_add(-root, y, 1.0);
    mul_add(root * error, mul_add(error, 0.555_555_6, 0.666_666_7), root).copysign(x)
}

#[inline]
pub(super) fn hypot(x: f32, y: f32) -> f32 {
    let (size_x, size_y) = (size(x), size(y));
    let (short, long) = if size_y > size_x { (size_x, size_y) } else { (size_y, size_x) };
    if !is_within(long, 1.0 / LARGE, LARGE) {
        return rare(move || edges::hypot(x, y));
    }
    let (short, long) = (f32::from_bits(short), f32::from_bits(long));
    sqrt(mul_add(long, long, short * short))
}

/// Up to which the error function is a polynomial.
const NEAR_0: f32 = 0.8;

/// erf(x) / x - 1, for `x` up to `NEAR_0`.
#[inline(always)]
fn erf_excess(x: f32) -> f32 {
    polynomial(
        x * x,
        [0.128_379_14, -0.376_125_2, 0.112_824_1, -0.026_796_257, 0.005_047_444, -0.000_632_435_5],
    )
}

/// 1 - erf(x), for `x` from `NEAR_0` to 4. Precise compared to 1.
#[inline(always)]
fn erf_complement(x: f32) -> f32 {
    let logarithm = polynomial(
        x,
        [
            -5.677_469_7e-5, -1.128_271_7, -0.636_141_5, -0.104_876_98, 0.022_697_665, -0.003_164_956_3,
            0.000_208_703_34,
        ],
    );
    let (n, t) = power(logarithm);
    scale(1.0 + t, n)
}

#[inline]
pub(super) fn erf(x: f32) -> f32 {
    if is_below(x, NEAR_0) {
        return mul_add(x, erf_excess(x), x);
    }
    if !is_below(x, 4.0) {
        return rare(move || edges::erf(x));
    }
    (1.0 - erf_complement(x.abs())).copysign(x)
}

#[inline]
pub(super) fn erfc(x: f32) -> f32 {
    if is_below(x, NEAR_0) {
        return mul_add(-x, erf_excess(x), 1.0 - x);
    }
    if x.is_sign_negative() && is_below(x, 4.0) {
        return 2.0 - erf_complement(-x);
    }
    // From about 9.2 on, it is below 2^-126.
    if !is_within(x.to_bits(), NEAR_0, 9.0) {
        return rare(move || edges::erfc(x));
    }
    // e^(-x^2) p / (x + K), with p as a polynomial of (x - K) / (x + K).
    const K: f32 = 1.644_531_3;
    const FIRST: f32 = 0.984_855_95;
    let sum = x + K;
    let q = 1.0 / sum;
    let u = (x - K) * q;
    let others = polynomial(
        u,
        [
            -0.567_768_6, 0.135_619_01, 0.032_695_44, -0.018_213_741, -0.006_644_497, 0.002_254_398_3,
            0.002_127_667, -0.000_715_960_34,
        ],
    );
    let beyond = u * others;
    let p = FIRST + beyond;
    let scaled = q * p;
    let square = x * x;
    let (exponent, n) = nearest(-square * LOG2_E);
    let coarse = mul_add(n, -LN_2, -square);
    let fine = mul_add(n, 1.904_654_2e-9, mul_add(-x, x, square));
    let r = coarse + fine;
    // What rounding left of `sum` and `q`, of `u`, with about the slope of `p`, of
    // `beyond`, `p` and `scaled`, and of `r`.
    let of_q = mul_add(-q, sum, 1.0) - q * (x - (sum - K));
    let of_u = mul_add(u, of_q, mul_add(x - K, q, -u));
    let of_p = mul_add(of_u, mul_add(u, 0.28, -0.57), mul_add(u, others, -beyond) + (beyond - (p - FIRST)));
    let of_scaled = mul_add(q, of_p, mul_add(q, p, -scaled));
    let of_r = coarse - r + fine;
    let rest = mul_add(scaled, mul_add(r * r, power_excess(r), of_q + of_r), of_scaled);
    scale(scaled + mul_add(scaled, r, rest), exponent)
}

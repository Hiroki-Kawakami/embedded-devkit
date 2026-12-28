/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The functions of `Wide` for all `f32`: what is not finite, beyond their
 * range, or so close to 0 that the result is the argument.
 *
 * They compare the bits of the numbers, as comparing the numbers takes a call
 * without an FPU.
 */

use core::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use super::round::bits::trunc;
use super::special;
use super::wide::{self, LOG2_E, LOG10_E, Wide};

/// 2^-12, below which x^3 does not matter to x.
pub(super) const SMALL: f32 = 1.0 / 4096.0;
/// 2^-25, below which x^2 does not matter to x, nor x to 1.
pub(super) const TINY: f32 = SMALL / 8192.0;
const ONE: u32 = 1f32.to_bits();
pub(super) const INFINITY: u32 = f32::INFINITY.to_bits();

/// The bits of `|x|`, which are in the order of the numbers, with NaN above
/// `INFINITY`.
#[inline(always)]
pub(super) fn size(x: f32) -> u32 {
    x.to_bits() & 0x7fff_ffff
}

/// Whether `size` is that of a number from `least` to below `limit`.
#[inline(always)]
pub(super) fn is_within(size: u32, least: f32, limit: f32) -> bool {
    size.wrapping_sub(least.to_bits()) < limit.to_bits() - least.to_bits()
}

#[inline(always)]
pub(super) fn is_below(x: f32, limit: f32) -> bool {
    size(x) < limit.to_bits()
}

/// Whether `size` is that of a finite number but 0.
#[inline(always)]
pub(super) fn is_usual(size: u32) -> bool {
    size.wrapping_sub(1) < INFINITY - 1
}

/// `f` of a finite number, but `x` itself below 2^-12.
#[inline(always)]
fn of_finite(x: f32, f: impl Fn(Wide) -> Wide) -> f32 {
    if is_within(size(x), SMALL, f32::INFINITY) {
        f(Wide::new(x)).f32()
    } else if is_below(x, SMALL) {
        x
    } else {
        f32::NAN
    }
}

#[inline]
pub(super) fn sin(x: f32) -> f32 {
    of_finite(x, wide::sin)
}

#[inline]
pub(super) fn cos(x: f32) -> f32 {
    if size(x) >= INFINITY { f32::NAN } else { wide::cos(Wide::new(x)).f32() }
}

#[inline]
pub(super) fn sin_cos(x: f32) -> (f32, f32) {
    if is_within(size(x), SMALL, f32::INFINITY) {
        let (sin, cos) = wide::sin_cos(Wide::new(x));
        (sin.f32(), cos.f32())
    } else if is_below(x, SMALL) {
        (x, 1.0)
    } else {
        (f32::NAN, f32::NAN)
    }
}

#[inline]
pub(super) fn tan(x: f32) -> f32 {
    of_finite(x, wide::tan)
}

#[inline]
pub(super) fn atan2(y: f32, x: f32) -> f32 {
    let (size_x, size_y) = (size(x), size(y));
    if is_usual(size_x) && is_usual(size_y) {
        return wide::atan2(Wide::new(y), Wide::new(x)).f32();
    }
    if size_x > INFINITY || size_y > INFINITY {
        return f32::NAN;
    }
    let angle = if size_x == INFINITY && size_y == INFINITY {
        if x.is_sign_negative() { 3.0 * FRAC_PI_4 } else { FRAC_PI_4 }
    } else if size_y == 0 || size_x == INFINITY {
        if x.is_sign_negative() { PI } else { 0.0 }
    } else {
        FRAC_PI_2
    };
    angle.copysign(y)
}

/// Of an exponent that is not finite.
fn power_of_special(exponent: f32) -> f32 {
    if size(exponent) > INFINITY {
        exponent
    } else if exponent.is_sign_negative() {
        0.0
    } else {
        f32::INFINITY
    }
}

#[inline]
pub(super) fn exp(x: f32) -> f32 {
    if size(x) >= INFINITY { power_of_special(x) } else { wide::exp(Wide::new(x)).f32() }
}

#[inline]
pub(super) fn exp2(x: f32) -> f32 {
    if size(x) >= INFINITY { power_of_special(x) } else { wide::power_of_2(wide::exponent(Wide::new(x))).f32() }
}

/// `f` of a number that is finite and above 0.
#[inline(always)]
fn logarithm(x: f32, f: impl Fn(Wide) -> Wide) -> f32 {
    if is_usual(x.to_bits()) {
        f(Wide::new(x)).f32()
    } else if size(x) == 0 {
        f32::NEG_INFINITY
    } else if x.to_bits() == INFINITY {
        x
    } else {
        f32::NAN
    }
}

#[inline]
pub(super) fn ln(x: f32) -> f32 {
    logarithm(x, wide::ln)
}

#[inline]
pub(super) fn log2(x: f32) -> f32 {
    logarithm(x, |x| wide::ln(x).mul(LOG2_E))
}

#[inline]
pub(super) fn log10(x: f32) -> f32 {
    logarithm(x, |x| wide::ln(x).mul(LOG10_E))
}

#[inline]
pub(super) fn powf(x: f32, y: f32) -> f32 {
    let (size_x, size_y) = (size(x), size(y));
    if is_usual(x.to_bits()) && size_y < INFINITY {
        return wide::exp_of_product(wide::ln(Wide::new(x)), Wide::new(y)).f32();
    }
    if size_y == 0 || x.to_bits() == ONE {
        return 1.0;
    }
    if size_x > INFINITY || size_y > INFINITY {
        return f32::NAN;
    }
    let whole = trunc(y).to_bits() == y.to_bits();
    // From 2^24 on, all numbers are even.
    let odd = whole && is_below(y, 16_777_216.0) && y as i32 & 1 != 0;
    let result = if !is_usual(size_x) || size_y == INFINITY {
        if size_x == ONE {
            1.0
        } else if (size_x > ONE) != y.is_sign_negative() {
            f32::INFINITY
        } else {
            0.0
        }
    } else if !whole {
        return f32::NAN;
    } else {
        wide::exp_of_product(wide::ln(Wide::new(x).abs()), Wide::new(y)).f32()
    };
    if x.is_sign_negative() && odd { -result } else { result }
}

#[inline]
pub(super) fn asin(x: f32) -> f32 {
    if size(x) > ONE { f32::NAN } else { of_finite(x, wide::asin) }
}

#[inline]
pub(super) fn acos(x: f32) -> f32 {
    if size(x) > ONE { f32::NAN } else { wide::acos(Wide::new(x)).f32() }
}

#[inline]
pub(super) fn sinh(x: f32) -> f32 {
    if size(x) == INFINITY { x } else { of_finite(x, special::sinh) }
}

#[inline]
pub(super) fn cosh(x: f32) -> f32 {
    if size(x) >= INFINITY { x.abs() } else { special::cosh(Wide::new(x)).f32() }
}

#[inline]
pub(super) fn tanh(x: f32) -> f32 {
    // Beyond 9.1, it is 1.
    if is_within(size(x), 10.0, f32::INFINITY) || size(x) == INFINITY {
        1f32.copysign(x)
    } else {
        of_finite(x, special::tanh)
    }
}

#[inline]
pub(super) fn asinh(x: f32) -> f32 {
    if size(x) == INFINITY { x } else { of_finite(x, special::asinh) }
}

#[inline]
pub(super) fn acosh(x: f32) -> f32 {
    if is_within(x.to_bits(), 1.0, f32::INFINITY) {
        special::acosh(Wide::new(x)).f32()
    } else if x.to_bits() == INFINITY {
        x
    } else {
        f32::NAN
    }
}

#[inline]
pub(super) fn atanh(x: f32) -> f32 {
    if is_below(x, 1.0) {
        of_finite(x, special::atanh)
    } else if size(x) == ONE {
        f32::INFINITY.copysign(x)
    } else {
        f32::NAN
    }
}

#[inline]
pub(super) fn exp_m1(x: f32) -> f32 {
    if is_within(size(x), TINY, f32::INFINITY) {
        wide::exp_m1(Wide::new(x)).f32()
    } else if x.to_bits() == f32::NEG_INFINITY.to_bits() {
        -1.0
    } else {
        x
    }
}

#[inline]
pub(super) fn ln_1p(x: f32) -> f32 {
    if x.is_sign_negative() && size(x) >= ONE {
        if size(x) == ONE { f32::NEG_INFINITY } else { f32::NAN }
    } else if is_within(size(x), TINY, f32::INFINITY) {
        wide::ln_1p(Wide::new(x)).f32()
    } else {
        x
    }
}

#[inline]
pub(super) fn cbrt(x: f32) -> f32 {
    if is_usual(size(x)) { special::cbrt(Wide::new(x)).f32() } else { x }
}

#[inline]
pub(super) fn hypot(x: f32, y: f32) -> f32 {
    let (size_x, size_y) = (size(x), size(y));
    if size_x < INFINITY && size_y < INFINITY {
        special::hypot(Wide::new(x), Wide::new(y)).f32()
    } else if size_x == INFINITY || size_y == INFINITY {
        f32::INFINITY
    } else {
        f32::NAN
    }
}

#[inline]
pub(super) fn erf(x: f32) -> f32 {
    if size(x) == 0 || size(x) > INFINITY {
        x
    } else if is_below(x, 1.0) {
        special::erf_small(Wide::new(x)).f32()
    } else if is_below(x, 4.0) {
        wide::ONE.sub(special::erfc_large(Wide::new(x).abs())).f32().copysign(x)
    } else {
        1f32.copysign(x)
    }
}

#[inline]
pub(super) fn erfc(x: f32) -> f32 {
    if size(x) > INFINITY {
        x
    } else if is_below(x, 1.0) {
        wide::ONE.sub(special::erf_small(Wide::new(x))).f32()
    } else if x.is_sign_positive() {
        if is_below(x, 10.5) { special::erfc_large(Wide::new(x)).f32() } else { 0.0 }
    } else if is_below(x, 4.0) {
        wide::TWO.sub(special::erfc_large(Wide::new(x).abs())).f32()
    } else {
        2.0
    }
}

/// Whether `x`, which is not 0, is a whole number below 0 or -∞.
fn is_pole(x: f32) -> bool {
    x.is_sign_negative() && trunc(x).to_bits() == x.to_bits()
}

#[inline]
pub(super) fn gamma(x: f32) -> f32 {
    if size(x) == 0 {
        f32::INFINITY.copysign(x)
    } else if size(x) > INFINITY {
        x
    } else if is_pole(x) {
        f32::NAN
    } else if x.is_sign_positive() && size(x) > 36f32.to_bits() {
        f32::INFINITY
    } else if size(x) > 50f32.to_bits() {
        if trunc(x) as i32 & 1 == 0 { -0.0 } else { 0.0 }
    } else {
        special::gamma(Wide::new(x)).f32()
    }
}

#[inline]
pub(super) fn ln_gamma(x: f32) -> (f32, i32) {
    if size(x) > INFINITY {
        return (x, 1);
    }
    if size(x) == 0 {
        return (f32::INFINITY, if x.is_sign_negative() { -1 } else { 1 });
    }
    if size(x) == INFINITY || is_pole(x) {
        return (f32::INFINITY, 1);
    }
    let (size, negative) = special::ln_gamma(Wide::new(x));
    (size.f32(), if negative { -1 } else { 1 })
}

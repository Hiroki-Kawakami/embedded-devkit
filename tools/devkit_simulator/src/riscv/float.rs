/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Single precision as RISC-V defines it, with the flags and the rounding modes
 * that Rust's operations leave out.
 */

pub const NX: u32 = 1 << 0;
const UF: u32 = 1 << 1;
const OF: u32 = 1 << 2;
const DZ: u32 = 1 << 3;
const NV: u32 = 1 << 4;

const NAN: u32 = 0x7fc0_0000;
const SIGN: u32 = 1 << 31;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rounding {
    Nearest,
    Zero,
    Down,
    Up,
    /// Ties away from zero.
    NearestAway,
}

impl Rounding {
    pub fn new(mode: u32) -> Option<Self> {
        [Self::Nearest, Self::Zero, Self::Down, Self::Up, Self::NearestAway].get(mode as usize).copied()
    }
}

fn is_signaling(bits: u32) -> bool {
    f32::from_bits(bits).is_nan() && bits & 1 << 22 == 0
}

/// `value` with a rounding error of the sign of `error` left out of it, as an
/// f32. That f64 has enough more digits for the result to be the exact one
/// rounded, once the last of them tells whether something was left out.
fn round(value: f64, error: f64, mode: Rounding, flags: &mut u32) -> u32 {
    if value.is_nan() {
        return NAN;
    }
    if value.is_infinite() {
        return (value as f32).to_bits();
    }
    let value = if error == 0.0 {
        value
    } else {
        let truncated = value.to_bits() - u64::from((error > 0.0) != (value > 0.0));
        f64::from_bits(truncated | 1)
    };
    let nearest = value as f32;
    let back = f64::from(nearest);
    if back == value {
        return nearest.to_bits();
    }
    *flags |= NX;
    let rounded = match mode {
        Rounding::Nearest => nearest,
        Rounding::Zero if back.abs() > value.abs() => toward_zero(nearest),
        Rounding::Down if back > value => nearest.next_down(),
        Rounding::Up if back < value => nearest.next_up(),
        Rounding::NearestAway if back.abs() < value.abs() => {
            let away = f32::from_bits(nearest.to_bits() + 1);
            let tie = f64::from(away).abs() - value.abs() == value.abs() - back.abs();
            if tie { away } else { nearest }
        }
        _ => nearest,
    };
    if rounded.is_infinite() || value.abs() >= 2f64.powi(128) {
        *flags |= OF;
    }
    if value.abs() < f64::from(f32::MIN_POSITIVE) * (1.0 - 2f64.powi(-25)) {
        *flags |= UF;
    }
    rounded.to_bits()
}

fn toward_zero(value: f32) -> f32 {
    f32::from_bits(value.to_bits() - 1)
}

/// Whether `fast`, which Rust computed, is right and changes no flag: NX is set
/// already, and a normal result has no other.
#[inline(always)]
fn is_done(fast: f32, mode: Rounding, flags: u32) -> bool {
    flags & NX != 0 && mode == Rounding::Nearest && fast.abs() > f32::MIN_POSITIVE && fast.abs() <= f32::MAX
}

fn signal(flags: &mut u32, inputs: &[u32]) {
    if inputs.iter().any(|&bits| is_signaling(bits)) {
        *flags |= NV;
    }
}

/// `product + c`, where `product` is exact.
fn sum(product: f64, c: f64, mode: Rounding, flags: &mut u32) -> u32 {
    let sum = product + c;
    if sum.is_nan() && !product.is_nan() && !c.is_nan() {
        *flags |= NV;
    }
    if sum == 0.0 && product.is_sign_negative() != c.is_sign_negative() && mode == Rounding::Down {
        return SIGN;
    }
    let error = if sum.is_finite() {
        let of_c = sum - product;
        (product - (sum - of_c)) + (c - of_c)
    } else {
        0.0
    };
    round(sum, error, mode, flags)
}

#[inline(always)]
pub fn add(a: u32, b: u32, mode: Rounding, flags: &mut u32) -> u32 {
    let (x, y) = (f32::from_bits(a), f32::from_bits(b));
    let fast = x + y;
    if is_done(fast, mode, *flags) {
        return fast.to_bits();
    }
    signal(flags, &[a, b]);
    sum(x.into(), y.into(), mode, flags)
}

#[inline(always)]
pub fn mul(a: u32, b: u32, mode: Rounding, flags: &mut u32) -> u32 {
    let (x, y) = (f32::from_bits(a), f32::from_bits(b));
    let fast = x * y;
    if is_done(fast, mode, *flags) {
        return fast.to_bits();
    }
    signal(flags, &[a, b]);
    let product = f64::from(x) * f64::from(y);
    if product.is_nan() && !x.is_nan() && !y.is_nan() {
        *flags |= NV;
    }
    round(product, 0.0, mode, flags)
}

/// `a * b + c`, rounded once.
#[inline(always)]
pub fn mul_add(a: u32, b: u32, c: u32, mode: Rounding, flags: &mut u32) -> u32 {
    let (x, y, z) = (f32::from_bits(a), f32::from_bits(b), f32::from_bits(c));
    let fast = x.mul_add(y, z);
    if is_done(fast, mode, *flags) {
        return fast.to_bits();
    }
    signal(flags, &[a, b, c]);
    let product = f64::from(x) * f64::from(y);
    if product.is_nan() && !x.is_nan() && !y.is_nan() {
        *flags |= NV;
    }
    sum(product, z.into(), mode, flags)
}

#[inline(always)]
pub fn div(a: u32, b: u32, mode: Rounding, flags: &mut u32) -> u32 {
    let (x, y) = (f32::from_bits(a), f32::from_bits(b));
    let fast = x / y;
    if is_done(fast, mode, *flags) {
        return fast.to_bits();
    }
    signal(flags, &[a, b]);
    let (x, y) = (f64::from(x), f64::from(y));
    let quotient = x / y;
    if quotient.is_nan() && !x.is_nan() && !y.is_nan() {
        *flags |= NV;
    }
    if y == 0.0 && x.is_finite() && x != 0.0 {
        *flags |= DZ;
    }
    let finite = quotient.is_finite() && y.is_finite();
    let error = if finite { (-quotient).mul_add(y, x) * y.signum() } else { 0.0 };
    round(quotient, error, mode, flags)
}

pub fn sqrt(a: u32, mode: Rounding, flags: &mut u32) -> u32 {
    signal(flags, &[a]);
    let x = f64::from(f32::from_bits(a));
    if x < 0.0 {
        *flags |= NV;
        return NAN;
    }
    let root = x.sqrt();
    let error = if root.is_finite() { (-root).mul_add(root, x) } else { 0.0 };
    round(root, error, mode, flags)
}

fn min_max(a: u32, b: u32, flags: &mut u32, pick_a: impl FnOnce(f32, f32) -> bool) -> u32 {
    signal(flags, &[a, b]);
    let (x, y) = (f32::from_bits(a), f32::from_bits(b));
    match (x.is_nan(), y.is_nan()) {
        (true, true) => NAN,
        (true, false) => b,
        (false, true) => a,
        _ if pick_a(x, y) => a,
        _ => b,
    }
}

pub fn min(a: u32, b: u32, flags: &mut u32) -> u32 {
    min_max(a, b, flags, |x, y| x < y || x == y && a & SIGN != 0)
}

pub fn max(a: u32, b: u32, flags: &mut u32) -> u32 {
    min_max(a, b, flags, |x, y| x > y || x == y && a & SIGN == 0)
}

pub fn eq(a: u32, b: u32, flags: &mut u32) -> bool {
    signal(flags, &[a, b]);
    f32::from_bits(a) == f32::from_bits(b)
}

fn compare(a: u32, b: u32, flags: &mut u32, f: impl FnOnce(&f32, &f32) -> bool) -> bool {
    let (x, y) = (f32::from_bits(a), f32::from_bits(b));
    if x.is_nan() || y.is_nan() {
        *flags |= NV;
    }
    f(&x, &y)
}

pub fn lt(a: u32, b: u32, flags: &mut u32) -> bool {
    compare(a, b, flags, f32::lt)
}

pub fn le(a: u32, b: u32, flags: &mut u32) -> bool {
    compare(a, b, flags, f32::le)
}

fn to_integer(a: u32, mode: Rounding, flags: &mut u32, min: f64, max: f64) -> f64 {
    let x = f64::from(f32::from_bits(a));
    if x.is_nan() {
        *flags |= NV;
        return max;
    }
    let rounded = match mode {
        Rounding::Nearest => x.round_ties_even(),
        Rounding::Zero => x.trunc(),
        Rounding::Down => x.floor(),
        Rounding::Up => x.ceil(),
        Rounding::NearestAway => x.round(),
    };
    if rounded < min || rounded > max {
        *flags |= NV;
    } else if rounded != x {
        *flags |= NX;
    }
    rounded.clamp(min, max)
}

pub fn to_i32(a: u32, mode: Rounding, flags: &mut u32) -> u32 {
    to_integer(a, mode, flags, i32::MIN.into(), i32::MAX.into()) as i32 as u32
}

pub fn to_u32(a: u32, mode: Rounding, flags: &mut u32) -> u32 {
    to_integer(a, mode, flags, 0.0, u32::MAX.into()) as u32
}

pub fn from_i32(a: u32, mode: Rounding, flags: &mut u32) -> u32 {
    round((a as i32).into(), 0.0, mode, flags)
}

pub fn from_u32(a: u32, mode: Rounding, flags: &mut u32) -> u32 {
    round(a.into(), 0.0, mode, flags)
}

pub fn classify(a: u32) -> u32 {
    use std::num::FpCategory::*;

    let x = f32::from_bits(a);
    let negative = a & SIGN != 0;
    let signed = |negative_bit: u32, positive_bit: u32| if negative { 1 << negative_bit } else { 1 << positive_bit };
    match x.classify() {
        Infinite => signed(0, 7),
        Normal => signed(1, 6),
        Subnormal => signed(2, 5),
        Zero => signed(3, 4),
        Nan if is_signaling(a) => 1 << 8,
        Nan => 1 << 9,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODES: [Rounding; 5] =
        [Rounding::Nearest, Rounding::Zero, Rounding::Down, Rounding::Up, Rounding::NearestAway];

    fn all(f: impl Fn(Rounding, &mut u32) -> u32) -> [(u32, u32); 5] {
        MODES.map(|mode| {
            let mut flags = 0;
            (f(mode, &mut flags), flags)
        })
    }

    #[test]
    fn rounds_in_each_direction() {
        let one = 1f32.to_bits();
        // Half of the last digit of 1.
        let tie = 2f32.powi(-24).to_bits();
        let up = one + 1;
        assert_eq!(all(|m, f| add(one, tie, m, f)), [(one, NX), (one, NX), (one, NX), (up, NX), (up, NX)]);
        let minus = |a: u32| a | SIGN;
        assert_eq!(
            all(|m, f| add(minus(one), minus(tie), m, f)),
            [(minus(one), NX), (minus(one), NX), (minus(up), NX), (minus(one), NX), (minus(up), NX)]
        );
    }

    #[test]
    fn nearest_is_what_rust_computes() {
        let mut state = 1u64;
        let mut random = || {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (state >> 32) as u32
        };
        let same = |bits: u32, value: f32| if value.is_nan() { bits == NAN } else { bits == value.to_bits() };
        for _ in 0..1_000_000 {
            let (a, b, c) = (random(), random(), random());
            let (x, y, z) = (f32::from_bits(a), f32::from_bits(b), f32::from_bits(c));
            let flags = &mut 0;
            let mode = Rounding::Nearest;
            assert!(same(add(a, b, mode, flags), x + y), "{x:e} + {y:e}");
            assert!(same(mul(a, b, mode, &mut 0), x * y), "{x:e} * {y:e}");
            assert!(same(div(a, b, mode, &mut 0), x / y), "{x:e} / {y:e}");
            assert!(same(sqrt(a, mode, &mut 0), x.sqrt()), "sqrt {x:e}");
            assert!(same(mul_add(a, b, c, mode, &mut 0), x.mul_add(y, z)), "{x:e} * {y:e} + {z:e}");
        }
    }

    #[test]
    fn overflow_depends_on_the_direction() {
        let max = f32::MAX.to_bits();
        let infinity = f32::INFINITY.to_bits();
        assert_eq!(
            all(|m, f| add(max, max, m, f)),
            [(infinity, OF | NX), (max, OF | NX), (max, OF | NX), (infinity, OF | NX), (infinity, OF | NX)]
        );
    }

    #[test]
    fn conversions_saturate() {
        let convert = |x: f32| {
            let mut flags = 0;
            (to_i32(x.to_bits(), Rounding::Zero, &mut flags) as i32, flags)
        };
        assert_eq!(convert(-1.5), (-1, NX));
        assert_eq!(convert(3e9), (i32::MAX, NV));
        assert_eq!(convert(f32::NAN), (i32::MAX, NV));
        let mut flags = 0;
        assert_eq!(to_u32((-0.5f32).to_bits(), Rounding::Zero, &mut flags), 0);
        assert_eq!(flags, NX);
    }
}

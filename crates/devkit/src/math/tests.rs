/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Against `std`, whose `f64` is precise enough to tell how far off an `f32` is.
 */

use super::round::bits;
use super::*;

/// For steps through all `f32`, a prime number.
const STEP: usize = 9973;

struct Random(u64);

impl Random {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(0x1405_7b7e_f767_814f);
        (self.0 >> 32) as u32
    }

    /// Any bits, numbers near 1, small whole numbers, and what is special.
    fn f32(&mut self) -> f32 {
        let special = [0.0, 1.0, 2.0, 0.5, f32::INFINITY, f32::NAN, f32::MAX, f32::MIN_POSITIVE, 1e-45];
        let bits = self.next();
        match self.next() >> 28 {
            0..=1 => special[bits as usize / 2 % special.len()] * if bits & 1 == 0 { 1.0 } else { -1.0 },
            2..=3 => (bits as i32 % 100) as f32,
            4..=5 => f32::from_bits(bits & 0x807f_ffff),
            6..=10 => f32::from_bits(bits & 0x807f_ffff | (112 + (bits >> 23 & 31)) << 23),
            _ => f32::from_bits(bits),
        }
    }
}

/// How far `ours` is from `exact`, in units of the last place of an `f32`.
fn distance(ours: f32, exact: f64) -> f64 {
    let nearest = exact as f32;
    if ours == nearest || ours.is_nan() && nearest.is_nan() {
        return if ours == 0.0 && ours.is_sign_negative() != nearest.is_sign_negative() { f64::INFINITY } else { 0.0 };
    }
    let limit = 2f64.powi(128);
    let ours = if ours.is_infinite() { limit.copysign(f64::from(ours)) } else { f64::from(ours) };
    let exponent = (nearest.abs().clamp(f32::MIN_POSITIVE, f32::MAX).to_bits() >> 23) as i32 - 150;
    (ours - exact.clamp(-limit, limit)).abs() / 2f64.powi(exponent)
}

fn check(name: &str, most: f64, ours: fn(f32) -> f32, exact: fn(f64) -> f64) {
    for bits in (0..=u32::MAX).step_by(STEP).chain([0, 1 << 31, 0x3f80_0000, 0xbf80_0000, 0x7f80_0000, 0xff80_0000]) {
        let x = f32::from_bits(bits);
        let (y, want) = (ours(x), exact(f64::from(x)));
        let off = distance(y, want);
        assert!(off <= most, "{name}({x:e}): {y:e}, not {want:e}, off by {off}");
    }
}

fn check_pairs(name: &str, most: f64, ours: fn(f32, f32) -> f32, exact: fn(f64, f64) -> f64) {
    let mut random = Random(1);
    for _ in 0..300_000 {
        let (x, y) = (random.f32(), random.f32());
        let (z, want) = (ours(x, y), exact(f64::from(x), f64::from(y)));
        let off = distance(z, want);
        assert!(off <= most, "{name}({x:e}, {y:e}): {z:e}, not {want:e}, off by {off}");
    }
}

macro_rules! precise {
    ($($name:ident: $exact:expr;)*) => {
        mod with_integers {
            use super::*;

            $(
                #[test]
                fn $name() {
                    check(stringify!($name), 1.0, edges::$name, $exact);
                }
            )*
        }

        mod with_fpu {
            use super::*;

            $(
                #[test]
                fn $name() {
                    check(stringify!($name), 2.0, float::$name, $exact);
                }
            )*
        }
    };
}

precise! {
    sin: f64::sin;
    cos: f64::cos;
    tan: f64::tan;
    asin: f64::asin;
    acos: f64::acos;
    exp: f64::exp;
    exp2: f64::exp2;
    exp_m1: f64::exp_m1;
    ln: f64::ln;
    log2: f64::log2;
    log10: f64::log10;
    ln_1p: f64::ln_1p;
    sinh: f64::sinh;
    cosh: f64::cosh;
    tanh: f64::tanh;
    // Those of `std` are not precise near 0 and 1.
    asinh: |x| {
        let a = x.abs();
        if a.is_infinite() { x } else { (a + a * a / (1.0 + a.hypot(1.0))).ln_1p().copysign(x) }
    };
    acosh: |x| {
        let t = x - 1.0;
        if t < 0.0 { f64::NAN } else { (t + (t * (t + 2.0)).sqrt()).ln_1p() }
    };
    atanh: |x| (0.5 * (2.0 * x.abs() / (1.0 - x.abs())).ln_1p()).copysign(x);
    cbrt: f64::cbrt;
}

#[test]
fn functions_of_two() {
    check_pairs("atan2", 1.0, edges::atan2, f64::atan2);
    check_pairs("atan2 with FPU", 2.0, float::atan2, f64::atan2);
    check_pairs("powf", 2.0, edges::powf, f64::powf);
    check_pairs("hypot", 1.0, edges::hypot, f64::hypot);
    check_pairs("hypot with FPU", 2.0, float::hypot, f64::hypot);
    check_pairs("fmod", 0.0, parts::fmod, |x, y| x % y);
}

#[test]
fn sin_cos_is_both() {
    for x in (0..=u32::MAX).step_by(STEP).map(f32::from_bits).filter(|x| x.is_finite()) {
        assert_eq!(edges::sin_cos(x), (edges::sin(x), edges::cos(x)), "{x:e}");
        assert_eq!(float::sin_cos(x), (float::sin(x), float::cos(x)), "{x:e}");
    }
}

#[test]
fn rounds_exactly() {
    check("sqrt", 0.5, bits::sqrt, f64::sqrt);
    let check = |name, ours, exact| check(name, 0.0, ours, exact);
    check("floor", bits::floor, f64::floor);
    check("ceil", bits::ceil, f64::ceil);
    check("trunc", bits::trunc, f64::trunc);
    check("round", bits::round, f64::round);
    check("round_ties_even", bits::round_ties_even, f64::round_ties_even);
    for x in (0..=u32::MAX).step_by(STEP).map(f32::from_bits).chain([0.5, -0.5, 1.5, -2.5, 0.499_999_97, 2e9, -3e9]) {
        assert!(same(bits::sqrt(x), x.sqrt()), "{x:e}");
        assert_eq!((bits::round_to_i32(x), round_to_i32(x)), (x.round() as i32, x.round() as i32), "{x:e}");
    }
}

#[test]
fn searches_for_leading_zeros() {
    let mut random = Random(7);
    for zeros in 0..32 {
        let top = 1 << 31 >> zeros;
        for x in [top, top | random.next() & (top - 1), top | (top - 1)] {
            assert_eq!(bits::search_leading_zeros(x), zeros, "{x:#x}");
        }
    }
}

fn same(a: f32, b: f32) -> bool {
    a.to_bits() == b.to_bits() || a.is_nan() && b.is_nan()
}

#[test]
fn mul_add_rounds_once() {
    let mut random = Random(2);
    for i in 0..1_000_000 {
        let (x, y, z) = (random.f32(), random.f32(), random.f32());
        // Which leaves only what rounding the product lost.
        let z = if i % 4 == 0 { -(x * y) } else { z };
        let (ours, std) = (bits::mul_add(x, y, z), x.mul_add(y, z));
        assert!(same(ours, std), "{x:e} * {y:e} + {z:e}: {ours:e}, not {std:e}");
    }
}

#[test]
fn takes_numbers_apart() {
    let mut random = Random(3);
    for x in (0..=u32::MAX).step_by(STEP).map(f32::from_bits).filter(|x| x.is_finite()) {
        let (m, e) = frexp(x);
        assert!(same(ldexp(m, e), x), "{x:e}");
        assert!(x == 0.0 || (0.5..1.0).contains(&m.abs()) && ilogb(x) == e - 1, "{x:e}");
        let n = random.next() as i32 % 200;
        assert!(same(ldexp(x, n), (f64::from(x) * 2f64.powi(n)) as f32), "{x:e} * 2^{n}");
        let (rest, whole) = modf(x);
        assert!(whole == x.trunc() && rest == x.fract() && rest.is_sign_negative() == x.is_sign_negative(), "{x:e}");
    }
    assert_eq!((ilogb(0.0), ilogb(f32::INFINITY), modf(f32::NEG_INFINITY)), (i32::MIN, i32::MAX, (-0.0, f32::NEG_INFINITY)));
}

#[test]
fn remainders_are_of_the_nearest_multiple() {
    let results: Vec<_> = [(5.0, 3.0), (-5.0, 3.0), (4.5, 3.0), (7.5, 3.0), (1.0, 3.0), (-6.0, 3.0), (1.0, f32::INFINITY)]
        .map(|(x, y)| remquo(x, y))
        .into();
    assert_eq!(results, [(-1.0, 2), (1.0, -2), (-1.5, 2), (1.5, 2), (1.0, 0), (-0.0, -2), (1.0, 0)]);
    assert!(remainder(1.0, 0.0).is_nan() && remainder(f32::INFINITY, 1.0).is_nan() && remainder(-6.0, 3.0).is_sign_negative());
    let mut random = Random(4);
    for _ in 0..300_000 {
        let (x, y) = (random.f32(), random.f32());
        let (wide_x, wide_y) = (f64::from(x), f64::from(y));
        if y.is_finite() && (wide_x / wide_y).abs() < 2f64.powi(24) {
            let n = (wide_x / wide_y).round_ties_even();
            assert_eq!(f64::from(remainder(x, y)), wide_x - n * wide_y, "{x:e} {y:e}");
        }
    }
}

#[test]
fn special_functions() {
    // From tables, to more digits than an `f32` has.
    for (x, erf, erfc) in [
        (0.5, 0.520_499_877_8, 0.479_500_122_2),
        (1.0, 0.842_700_792_9, 0.157_299_207_1),
        (2.0, 0.995_322_265_0, 0.004_677_734_981),
        (-1.5, -0.966_105_146_5, 1.966_105_146_5),
        (5.0, 1.0, 1.537_459_794_4e-12),
    ] {
        assert!(distance(edges::erf(x), erf) <= 1.0 && distance(edges::erfc(x), erfc) <= 1.0, "{x}");
        assert!(distance(float::erf(x), erf) <= 2.0 && distance(float::erfc(x), erfc) <= 2.0, "{x}");
    }
    // `std` has none to compare with, so what both may be off adds up.
    for x in (0..=u32::MAX).step_by(STEP).map(f32::from_bits) {
        assert!(distance(float::erf(x), edges::erf(x).into()) <= 3.0, "erf({x:e})");
        assert!(distance(float::erfc(x), edges::erfc(x).into()) <= 3.0, "erfc({x:e})");
    }
    let mut factorial = 1.0;
    for n in 1..=34 {
        assert!(distance(gamma(n as f32), factorial) <= 2.0, "{n}");
        assert!(distance(ln_gamma(n as f32).0, factorial.ln()) <= 2.0, "{n}");
        factorial *= f64::from(n);
    }
    let root = std::f64::consts::PI.sqrt();
    assert!(distance(gamma(0.5), root) <= 1.0 && distance(gamma(-0.5), -2.0 * root) <= 1.0);
    assert!((ln_gamma(-0.5).0 - 1.265_512_1).abs() < 1e-6 && ln_gamma(-0.5).1 == -1 && ln_gamma(-1.5).1 == 1);
    // ln(π / (10.5 Γ(10.5)))
    assert!((ln_gamma(-10.5).0 + 15.147_271).abs() < 2e-6 && ln_gamma(-10.5).1 == -1);
    assert!(gamma(-1.0).is_nan() && gamma(36.0).is_infinite() && gamma(-0.0) == f32::NEG_INFINITY);
    for (erf, erfc) in [(edges::erf as fn(f32) -> f32, edges::erfc as fn(f32) -> f32), (float::erf, float::erfc)] {
        assert!(erf(f32::INFINITY) == 1.0 && erfc(f32::NEG_INFINITY) == 2.0 && erfc(11.0) == 0.0);
    }
}

#[test]
fn fast_ones_are_as_close_as_they_say() {
    let mut random = Random(5);
    let mut between = |from: f32, to: f32| from + (to - from) * (random.next() >> 8) as f32 / 16_777_216.0;
    for _ in 0..1_000_000 {
        let (x, y) = (between(-100.0, 100.0), between(-100.0, 100.0));
        let (wide_x, wide_y) = (f64::from(x), f64::from(y));
        assert!((f64::from(atan2_fast(y, x)) - wide_y.atan2(wide_x)).abs() < 0.000_02, "{y} {x}");
        let (sin, cos) = sin_cos_fast(x);
        assert!((f64::from(sin) - wide_x.sin()).abs() < 0.000_02 && (f64::from(cos) - wide_x.cos()).abs() < 0.000_02, "{x}");
        let relative = |ours: f32, exact: f64| (f64::from(ours) / exact - 1.0).abs();
        let e = x * 0.87;
        assert!(relative(exp_fast(e), f64::from(e).exp()) < 0.000_1, "{e}");
        assert!(relative(exp2_fast(x), wide_x.exp2()) < 0.000_1, "{x}");
        let log = wide_x.abs().log2();
        assert!(relative(log2_fast(x.abs()), log) < 0.000_1 || log == 0.0, "{x}");
        assert!((f64::from(log2_fast(x.abs())) - log).abs() < 0.000_04, "{x}");
        let (base, exponent) = (x.abs() / 10.0, y / 10.0);
        let power = f64::from(base).powf(f64::from(exponent));
        if power > 1e-37 && power < 1e38 {
            let most = 0.000_1 * f64::from(exponent.abs().max(1.0));
            assert!(relative(powf_fast(base, exponent), power) < most, "{base} {exponent}");
        }
    }
    assert_eq!((atan2_fast(0.0, 0.0), exp_fast(-200.0), exp_fast(200.0)), (0.0, 0.0, f32::INFINITY));
}

#[test]
fn arithmetic_is_that_of_the_host() {
    use super::arithmetic::*;
    let mut random = Random(6);
    for _ in 0..2_000_000 {
        let (x, y) = (random.f32(), random.f32());
        let (a, b) = (x.to_bits(), y.to_bits());
        let quotient = div(a, b, |n, d| (n / d, n % d));
        for (name, ours, host) in [("+", add(a, b), x + y), ("*", mul(a, b), x * y), ("/", quotient, x / y)] {
            assert!(same(f32::from_bits(ours), host), "{x:e} {name} {y:e}: {:e}, not {host:e}", f32::from_bits(ours));
        }
        assert_eq!((to_i32(a), to_u32(a)), (x as i32, x as u32), "{x:e}");
        assert_eq!((to_i64(a), to_u64(a)), (x as i64, x as u64), "{x:e}");
        let n = (u64::from(random.next()) << 32 | u64::from(random.next())) >> (random.next() >> 26);
        // Halves, too, which most numbers are far from.
        let n = if b & 1 == 0 { n } else { n & !0 << (b >> 1 & 63) };
        assert_eq!((from_i64(n as i64), from_u64(n)), ((n as i64 as f32).to_bits(), (n as f32).to_bits()), "{n}");
    }
}

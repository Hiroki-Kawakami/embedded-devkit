/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the codecs need beyond `devkit::math`.
 */

use core::f64::consts::{LN_2, LOG2_E, SQRT_2};

use devkit::math::round_ties_even;

/// The nearest whole number, from halves to the even one.
#[inline(always)]
pub(crate) fn round_even(x: f32) -> i32 {
    round_ties_even(x) as i32
}

/// The nearest whole number, from halves up.
pub(crate) fn round_half_up(x: f64) -> i32 {
    let x = x + 0.5;
    let n = x as i32;
    if f64::from(n) > x { n - 1 } else { n }
}

/// Within a few units of the last place, for normal numbers above 0.
pub(crate) fn log2(x: f64) -> f64 {
    let bits = x.to_bits();
    let mut exponent = (bits >> 52) as i32 - 1023;
    let mut m = f64::from_bits(bits & ((1 << 52) - 1) | 1023 << 52);
    if m > SQRT_2 {
        m *= 0.5;
        exponent += 1;
    }
    let s = (m - 1.0) / (m + 1.0);
    let sum = (0..11).rev().fold(0.0, |sum, n| sum * s * s + 1.0 / f64::from(2 * n + 1));
    f64::from(exponent) + 2.0 * LOG2_E * s * sum
}

/// `x` to the power of `y`, for `x` as `log2` takes it and results that are
/// normal numbers.
pub(crate) fn pow(x: f64, y: f64) -> f64 {
    let exponent = y * log2(x);
    let n = round_half_up(exponent);
    let f = (exponent - f64::from(n)) * LN_2;
    let sum = (1..16).rev().fold(1.0, |sum, k| 1.0 + sum * f / f64::from(k));
    sum * f64::from_bits(((n + 1023) as u64) << 52)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_halves() {
        for (x, even) in [(2.5, 2), (3.5, 4), (-2.5, -2), (-0.6, -1)] {
            assert_eq!(round_even(x), even);
        }
        for (x, up) in [(2.5, 3), (-2.5, -2), (-2.6, -3), (0.4, 0), (-1.0, -1)] {
            assert_eq!(round_half_up(x), up);
        }
    }

    #[test]
    fn matches_std_on_ratios_of_bands() {
        for a in 1..=128 {
            for b in 1..=128 {
                let ratio = f64::from(a) / f64::from(b);
                assert!((log2(ratio) - ratio.log2()).abs() < 1e-14, "{a}/{b}");
                for n in 1..=64 {
                    let y = f64::from(n) / 64.0;
                    assert!((pow(ratio, y) / ratio.powf(y) - 1.0).abs() < 1e-14, "{a}/{b} ^ {y}");
                }
            }
        }
    }
}

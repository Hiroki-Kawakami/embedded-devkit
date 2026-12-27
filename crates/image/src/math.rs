/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::f64::consts::{LN_2, SQRT_2};

/// Halves go away from zero.
pub(crate) fn round(x: f64) -> i32 {
    core::f64::math::round(x) as i32
}

/// `x` to the power of `y`, for `x` from 0 on. `core` has none.
pub(crate) fn powf(x: f32, y: f32) -> f32 {
    if y == 0.0 {
        return 1.0;
    }
    if x <= 0.0 {
        return if y > 0.0 { 0.0 } else { f32::INFINITY };
    }
    exp(ln(f64::from(x)) * f64::from(y)) as f32
}

/// For normal numbers above 0, which every `f32` above 0 is as an `f64`.
fn ln(x: f64) -> f64 {
    let bits = x.to_bits();
    let mut exponent = (bits >> 52) as i32 - 1023;
    let mut m = f64::from_bits(bits & ((1 << 52) - 1) | 1023 << 52);
    if m > SQRT_2 {
        m /= 2.0;
        exponent += 1;
    }
    let z = (m - 1.0) / (m + 1.0);
    let z2 = z * z;
    let series = (0..12).rev().fold(0.0, |sum, k| sum * z2 + 1.0 / f64::from(2 * k + 1));
    2.0 * z * series + f64::from(exponent) * LN_2
}

fn exp(x: f64) -> f64 {
    let n = round((x / LN_2).clamp(-1000.0, 1000.0));
    let r = x - f64::from(n) * LN_2;
    let series = (1..14).rev().fold(1.0, |sum, k| 1.0 + sum * r / f64::from(k));
    series * f64::from_bits(((n + 1023) as u64) << 52)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_halves_away_from_zero() {
        assert_eq!((round(2.5), round(-3.5), round(2.4)), (3, -4, 2));
    }

    #[test]
    fn powers_are_those_of_std() {
        for y in [0.0, 0.3, 1.0 / 2.4, 1.0, 1.8, 2.2, 2.4, -1.5, 40.0] {
            for i in 0..=4096 {
                let x = i as f32 / 1024.0;
                let (ours, std) = (powf(x, y), x.powf(y));
                assert!(ours == std || (ours - std).abs() <= std * f32::EPSILON, "{x} to {y}: {ours}, not {std}");
            }
        }
    }
}

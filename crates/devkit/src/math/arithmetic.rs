/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The arithmetic of `f32` on the bits of the numbers, for all of them. For what
 * arch and SoC crates replace functions of the compiler with, which may leave
 * the rare numbers to these.
 */

use super::round::bits::{leading_zeros, normalize};

const SIGN: u32 = 1 << 31;
const INFINITY: u32 = 0x7f80_0000;
const NAN: u32 = 0x7fc0_0000;

/// The number of `m / 2^29 * 2^(e - 127)`, for `m` from 2^29 to 2^30 or, with an
/// `e` of 1, below. The lowest bit of `m` stands for all below it.
#[inline(always)]
fn round(sign: u32, e: i32, m: u32) -> u32 {
    // The top bit of `m` adds 1 to the exponent.
    let bits = (((e - 1) as u32) << 23) + (m >> 6);
    let half = m & 0x3f;
    sign | (bits + u32::from(half > 0x20 || half == 0x20 && bits & 1 != 0))
}

/// `round` for any exponent.
#[inline(always)]
fn round_any(sign: u32, e: i32, m: u32) -> u32 {
    if e >= 255 {
        sign | INFINITY
    } else if e < 1 {
        round(sign, 1, shift_right(m, (1 - e) as u32))
    } else {
        round(sign, e, m)
    }
}

/// `x >> by`, with the bits that are lost in the lowest one.
#[inline(always)]
fn shift_right(x: u32, by: u32) -> u32 {
    if by >= 32 { u32::from(x != 0) } else { x >> by | u32::from(x >> by << by != x) }
}

/// The exponent, and the fraction with 23 bits after the point. `bits` are of a
/// finite number.
#[inline(always)]
fn split(bits: u32) -> (i32, u32) {
    let e = (bits >> 23 & 0xff) as i32;
    if e == 0 { (1, bits & 0x7f_ffff) } else { (e, bits & 0x7f_ffff | 0x80_0000) }
}

/// `split` with the top bit of the fraction set, for numbers but 0.
#[inline(always)]
fn split_normal(bits: u32) -> (i32, u32) {
    let (e, m) = split(bits);
    let zeros = if m >> 23 != 0 { 0 } else { leading_zeros(m) - 8 };
    (e - zeros as i32, m << zeros)
}

pub fn add(a: u32, b: u32) -> u32 {
    let (a, b) = if a << 1 < b << 1 { (b, a) } else { (a, b) };
    if a << 1 >= INFINITY << 1 {
        return if a << 1 > INFINITY << 1 || a ^ b == SIGN { NAN } else { a };
    }
    let ((e, ma), (eb, mb)) = (split(a), split(b));
    let sign = a & SIGN;
    let (ma, mb) = (ma << 6, shift_right(mb << 6, (e - eb) as u32));
    if (a ^ b) & SIGN == 0 {
        let m = ma + mb;
        if m < 1 << 30 {
            return round(sign, e, m);
        }
        return round_any(sign, e + 1, m >> 1 | m & 1);
    }
    let m = ma - mb;
    if m == 0 {
        return 0;
    }
    let by = (leading_zeros(m) as i32 - 2).min(e - 1);
    round(sign, e - by, m << by)
}

pub fn mul(a: u32, b: u32) -> u32 {
    let sign = (a ^ b) & SIGN;
    let (a, b) = (a & !SIGN, b & !SIGN);
    if a >= INFINITY || b >= INFINITY {
        return if a > INFINITY || b > INFINITY || a == 0 || b == 0 { NAN } else { sign | INFINITY };
    }
    if a == 0 || b == 0 {
        return sign;
    }
    let ((ea, ma), (eb, mb)) = (split_normal(a), split_normal(b));
    let product = u64::from(ma) * u64::from(mb);
    // From 2^29 to 2^31.
    let m = (product >> 17) as u32 | u32::from(product & 0x1_ffff != 0);
    let e = ea + eb - 127;
    if m < 1 << 30 { round_any(sign, e, m) } else { round_any(sign, e + 1, m >> 1 | m & 1) }
}

/// `divide` gives the quotient and the remainder of integers.
#[inline(always)]
pub fn div(a: u32, b: u32, divide: impl Fn(u32, u32) -> (u32, u32)) -> u32 {
    let sign = (a ^ b) & SIGN;
    let (a, b) = (a & !SIGN, b & !SIGN);
    if a >= INFINITY || b >= INFINITY {
        return if a > INFINITY || b > INFINITY || a == b { NAN } else if a == INFINITY { sign | INFINITY } else { sign };
    }
    if a == 0 || b == 0 {
        return if a == b { NAN } else if b == 0 { sign | INFINITY } else { sign };
    }
    let ((ea, ma), (eb, mb)) = (split_normal(a), split_normal(b));
    let (ma, e) = if ma < mb { (ma << 1, ea - eb + 126) } else { (ma, ea - eb + 127) };
    // 1 and 24 more bits of the quotient, 8 at a time.
    let (high, left) = divide((ma - mb) << 8, mb);
    let (middle, left) = divide(left << 8, mb);
    let (low, left) = divide(left << 8, mb);
    let quotient = 1 << 24 | high << 16 | middle << 8 | low;
    round_any(sign, e, quotient << 5 | u32::from(left != 0))
}

/// Towards 0, and 0 for NaN.
pub fn to_i32(a: u32) -> i32 {
    let after = 150 - (a >> 23 & 0xff) as i32;
    if after > 23 {
        return 0;
    }
    if after < -7 {
        return if a << 1 > INFINITY << 1 { 0 } else if a & SIGN != 0 { i32::MIN } else { i32::MAX };
    }
    let n = ((a << 8 | SIGN) >> (after + 8)) as i32;
    if a & SIGN != 0 { -n } else { n }
}

/// Towards 0, and 0 for NaN and what is below 0.
pub fn to_u32(a: u32) -> u32 {
    let after = 150 - (a >> 23) as i32;
    if a & SIGN != 0 || after > 23 {
        0
    } else if after >= -8 {
        (a << 8 | SIGN) >> (after + 8)
    } else if a > INFINITY {
        0
    } else {
        u32::MAX
    }
}

/// `|a|` towards 0, for numbers below 2^64.
#[inline(always)]
fn whole(a: u32) -> u64 {
    let e = (a >> 23 & 0xff) as i32 - 127;
    let m = a << 8 | SIGN;
    if e < 0 {
        0
    } else if e < 32 {
        u64::from(m >> (31 - e))
    } else {
        u64::from(m >> (63 - e)) << 32 | u64::from(m << 1 << (e - 32))
    }
}

/// Towards 0, and 0 for NaN.
#[inline]
pub fn to_i64(a: u32) -> i64 {
    const LIMIT: u32 = (127 + 63) << 23;
    if a & !SIGN >= LIMIT {
        return if a << 1 > INFINITY << 1 { 0 } else if a & SIGN != 0 { i64::MIN } else { i64::MAX };
    }
    let n = whole(a) as i64;
    if a & SIGN != 0 { -n } else { n }
}

/// Towards 0, and 0 for NaN and what is below 0.
#[inline]
pub fn to_u64(a: u32) -> u64 {
    const LIMIT: u32 = (127 + 64) << 23;
    if a < LIMIT {
        whole(a)
    } else if a > INFINITY {
        0
    } else {
        u64::MAX
    }
}

#[inline]
pub fn from_i64(n: i64) -> u32 {
    from_size(if n < 0 { SIGN } else { 0 }, n.unsigned_abs())
}

#[inline]
pub fn from_u64(n: u64) -> u32 {
    from_size(0, n)
}

#[inline(always)]
fn from_size(sign: u32, n: u64) -> u32 {
    if n == 0 {
        return 0;
    }
    let (m, is_inexact, zeros) = normalize(n);
    round(sign, 127 + 63 - zeros as i32, m >> 2 | m & 3 | u32::from(is_inexact))
}

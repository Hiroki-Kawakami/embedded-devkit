/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Exponents and remainders, all exact.
 */

use super::edges::{INFINITY, is_usual, size};
use super::round::bits::{pack, unpack};
use super::round::trunc;

/// `x` as `m * 2^e`, with `m` from 1/2 to 1. What is 0 or not finite comes back
/// with 0.
pub fn frexp(x: f32) -> (f32, i32) {
    if !is_usual(size(x)) {
        return (x, 0);
    }
    let (e, m) = unpack(x);
    (f32::from_bits(x.to_bits() & 1 << 31 | 126 << 23 | m & 0x7f_ffff), e + 1)
}

/// `x * 2^n`.
pub fn ldexp(x: f32, n: i32) -> f32 {
    if !is_usual(size(x)) {
        return x;
    }
    let (e, m) = unpack(x);
    pack(x.is_sign_negative(), u64::from(m) << 40, e + n.clamp(-1000, 1000))
}

/// The exponent of `x` as a power of 2, rounded down: `i32::MIN` for 0, and
/// `i32::MAX` for what is not finite.
pub fn ilogb(x: f32) -> i32 {
    if is_usual(size(x)) {
        unpack(x).0
    } else if size(x) == 0 {
        i32::MIN
    } else {
        i32::MAX
    }
}

/// What is after the point, and the whole number before it, both with the sign
/// of `x`.
pub fn modf(x: f32) -> (f32, f32) {
    let whole = trunc(x);
    let rest = if size(x) == INFINITY { 0.0 } else { x - whole };
    (rest.copysign(x), whole)
}

/// |x| modulo |y| in units of 2^e, and the lowest bits of the quotient. Both have
/// to be finite and not 0, and |x| at least |y| / 2.
#[inline(always)]
fn divide(x: f32, y: f32) -> (u32, u32, i32, u32) {
    let ((ex, mut m), (ey, my)) = (unpack(x), unpack(y));
    let mut left = ex - ey;
    if left < 0 {
        return (m, my << 1, ex, 0);
    }
    let mut quotient = m / my;
    m -= quotient * my;
    while left > 0 && m != 0 {
        let by = left.min(8);
        m <<= by;
        let q = m / my;
        m -= q * my;
        quotient = quotient << by | q;
        left -= by;
    }
    (m, my, ey, if left < 32 { quotient << left } else { 0 })
}

/// `x % y`.
#[cfg(any(test, target_os = "none"))]
pub(super) fn fmod(x: f32, y: f32) -> f32 {
    use super::round::bits::leading_zeros;
    let (size_x, size_y) = (size(x), size(y));
    if size_x >= INFINITY || size_y > INFINITY || size_y == 0 {
        return f32::NAN;
    }
    if size_x < size_y {
        return x;
    }
    let ((ex, mut m), (ey, my)) = (unpack(x), unpack(y));
    // A quotient of up to 8 bits, which most are, takes one step.
    let mut left = ex - ey;
    loop {
        let by = left.min(8);
        m = (m << by) % my;
        left -= by;
        if left == 0 {
            break;
        }
    }
    let sign = x.to_bits() & 1 << 31;
    if m == 0 {
        return f32::from_bits(sign);
    }
    let zeros = leading_zeros(m) as i32 - 8;
    let biased = ey + 126 - zeros;
    if biased < 0 {
        return pack(sign != 0, u64::from(m) << 40, ey);
    }
    f32::from_bits(sign | (((biased as u32) << 23) + (m << zeros)))
}

/// `x - n * y`, for the whole number `n` that is nearest to `x / y`, or the even
/// one of two.
pub fn remainder(x: f32, y: f32) -> f32 {
    remquo(x, y).0
}

/// `remainder`, and at least the lowest 3 bits of `n`, with its sign.
pub fn remquo(x: f32, y: f32) -> (f32, i32) {
    let (size_x, size_y) = (size(x), size(y));
    if size_x >= INFINITY || size_y > INFINITY || size_y == 0 {
        return (f32::NAN, 0);
    }
    if size_y == INFINITY || size_x == 0 || unpack(x).0 < unpack(y).0 - 1 {
        return (x, 0);
    }
    let (m, my, e, quotient) = divide(x, y);
    let up = m * 2 > my || m * 2 == my && quotient & 1 != 0;
    let (m, n) = if up { (my - m, quotient.wrapping_add(1)) } else { (m, quotient) };
    let r = pack(x.is_sign_negative() != up, u64::from(m) << 40, e);
    let n = (n & 0x7fff_ffff) as i32;
    // An exact multiple gives a 0 with the sign of `x`.
    let r = if m == 0 { r.copysign(x) } else { r };
    (r, if x.is_sign_negative() != y.is_sign_negative() { -n } else { n })
}

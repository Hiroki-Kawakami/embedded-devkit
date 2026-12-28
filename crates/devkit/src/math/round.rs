/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The functions whose results are exact or the nearest number, from the bits of
 * the numbers. Those that the CPU has an instruction for are that.
 */

use super::HAS_FPU;

#[cfg(any(target_feature = "f", target_feature = "vfp2sp", not(target_os = "none")))]
mod instructions {
    pub(in crate::math) use core::f32::math::{ceil, floor, mul_add, round, round_ties_even, sqrt, trunc};
}

// Never called, as `HAS_FPU` is false. `core` would call `compiler_builtins`.
#[cfg(not(any(target_feature = "f", target_feature = "vfp2sp", not(target_os = "none"))))]
mod instructions {
    pub(in crate::math) use super::bits::{ceil, floor, mul_add, round, round_ties_even, sqrt, trunc};
}

macro_rules! choose {
    ($($(#[$attribute:meta])* $name:ident($($x:ident),*);)*) => {
        $(
            $(#[$attribute])*
            #[inline(always)]
            pub fn $name($($x: f32),*) -> f32 {
                if HAS_FPU { instructions::$name($($x),*) } else { bits::$name($($x),*) }
            }
        )*
    };
}

choose! {
    /// Down to a whole number.
    floor(x);
    /// Up to a whole number.
    ceil(x);
    /// Towards 0 to a whole number.
    trunc(x);
    /// To the nearest whole number, from halves away from 0.
    round(x);
    /// To the nearest whole number, from halves to the even one.
    round_ties_even(x);
}

/// `x * y + z`, rounded once.
#[inline(always)]
pub fn mul_add(x: f32, y: f32, z: f32) -> f32 {
    if HAS_FPU { instructions::mul_add(x, y, z) } else { super::linked::mul_add(x, y, z) }
}

/// NaN below 0.
#[inline(always)]
pub fn sqrt(x: f32) -> f32 {
    if HAS_FPU { instructions::sqrt(x) } else { super::linked::sqrt(x) }
}

/// `round(x) as i32`, in fewer instructions.
#[inline(always)]
pub fn round_to_i32(x: f32) -> i32 {
    #[cfg(target_feature = "f")]
    {
        let n: i32;
        unsafe {
            core::arch::asm!("fcvt.w.s {}, {}, rmm", out(reg) n, in(freg) x, options(pure, nomem, nostack));
        }
        if x.is_nan() { 0 } else { n }
    }
    #[cfg(not(target_feature = "f"))]
    if HAS_FPU { round(x) as i32 } else { bits::round_to_i32(x) }
}

/// The whole number nearest to `x`, which is below 2^31, from halves to the even
/// one.
#[inline(always)]
pub(super) fn nearest(x: f32) -> (i32, f32) {
    #[cfg(target_feature = "f")]
    {
        let n: i32;
        unsafe {
            core::arch::asm!("fcvt.w.s {}, {}, rne", out(reg) n, in(freg) x, options(pure, nomem, nostack));
        }
        (n, n as f32)
    }
    #[cfg(not(target_feature = "f"))]
    {
        let n = round_ties_even(x);
        (n as i32, n)
    }
}

pub(super) mod bits {
    use crate::math::edges::{INFINITY, size};

    const TOP: u32 = 1 << 31;
    const ONE: u32 = 0x3f80_0000;

    /// Whether the CPU has an instruction for `leading_zeros`.
    const COUNTS_ZEROS: bool = cfg!(any(target_feature = "zbb", target_feature = "v7", not(target_os = "none")));

    /// `x.leading_zeros()` for numbers but 0, without the 30 instructions that the
    /// compiler takes where the CPU has none.
    #[inline(always)]
    pub fn leading_zeros(x: u32) -> u32 {
        if COUNTS_ZEROS { x.leading_zeros() } else { search_leading_zeros(x) }
    }

    #[inline(always)]
    pub fn search_leading_zeros(mut x: u32) -> u32 {
        let mut zeros = 0;
        for by in [16, 8, 4, 2, 1] {
            if x >> (32 - by) == 0 {
                x <<= by;
                zeros += by;
            }
        }
        zeros
    }

    /// The upper 32 bits of `m`, which must not be 0, after a shift that sets the
    /// top one, whether bits are left below them, and by how much that shifts.
    #[inline(always)]
    pub fn normalize(m: u64) -> (u32, bool, u32) {
        let (high, low) = ((m >> 32) as u32, m as u32);
        if high == 0 {
            let zeros = leading_zeros(low);
            return (low << zeros, false, 32 + zeros);
        }
        let zeros = leading_zeros(high);
        if zeros == 0 {
            return (high, low != 0, 0);
        }
        (high << zeros | low >> (32 - zeros), low << zeros != 0, zeros)
    }

    /// How many of the lowest bits of `x` are after the point: 23 for 1, and
    /// more below it.
    #[inline(always)]
    fn after_point(bits: u32) -> i32 {
        150 - (bits >> 23 & 0xff) as i32
    }

    #[inline(always)]
    pub fn trunc(x: f32) -> f32 {
        let bits = x.to_bits();
        let after = after_point(bits);
        if after <= 0 {
            x
        } else if after > 23 {
            f32::from_bits(bits & TOP)
        } else {
            f32::from_bits(bits >> after << after)
        }
    }

    /// Away from 0 unless whole, if `up`, else towards it.
    #[inline(always)]
    fn directed(x: f32, up: bool) -> f32 {
        let bits = x.to_bits();
        let after = after_point(bits);
        if after <= 0 {
            return x;
        }
        if after > 23 {
            return f32::from_bits(bits & TOP | if up && bits << 1 != 0 { ONE } else { 0 });
        }
        let below = (1u32 << after) - 1;
        f32::from_bits((bits + if up { below } else { 0 }) & !below)
    }

    #[inline(always)]
    pub fn floor(x: f32) -> f32 {
        directed(x, x.is_sign_negative())
    }

    #[inline(always)]
    pub fn ceil(x: f32) -> f32 {
        directed(x, x.is_sign_positive())
    }

    #[inline(always)]
    pub fn round(x: f32) -> f32 {
        let bits = x.to_bits();
        let after = after_point(bits);
        if after <= 0 {
            return x;
        }
        if after > 23 {
            return f32::from_bits(bits & TOP | if after == 24 { ONE } else { 0 });
        }
        f32::from_bits((bits + (1 << after >> 1)) >> after << after)
    }

    #[inline(always)]
    pub fn round_ties_even(x: f32) -> f32 {
        let bits = x.to_bits();
        let after = after_point(bits);
        if after <= 0 {
            return x;
        }
        if after > 23 {
            return f32::from_bits(bits & TOP | if after == 24 && bits << 9 != 0 { ONE } else { 0 });
        }
        // The last bit before the point is that of the exponent for 1.5, which
        // is odd, too.
        let odd = bits >> after & 1;
        f32::from_bits((bits + (1 << after >> 1) - (odd ^ 1)) >> after << after)
    }

    #[cfg(any(test, not(target_feature = "f")))]
    #[inline(always)]
    pub fn round_to_i32(x: f32) -> i32 {
        let bits = x.to_bits();
        let after = after_point(bits);
        let m = bits & 0x7f_ffff | 0x80_0000;
        let n = if after > 24 {
            0
        } else if after > 0 {
            (m + (1 << after >> 1)) >> after
        } else if after > -8 {
            m << -after
        } else if x.is_nan() {
            0
        } else {
            return if bits & TOP != 0 { i32::MIN } else { i32::MAX };
        };
        if bits & TOP != 0 { (n as i32).wrapping_neg() } else { n as i32 }
    }

    /// 2^8 / √a for `a` in the middle of each 32nd from 1 to 4.
    static RECIPROCAL_ROOTS: [u8; 96] = {
        let mut table = [0; 96];
        let mut i = 0;
        while i < 96 {
            let root = ((1u64 << 32) * 64 / (65 + 2 * i as u64)).isqrt();
            table[i] = ((root + 128) >> 8) as u8;
            i += 1;
        }
        table
    };

    /// About 1 / √a in Q8, for `a` from 1 to 4 in Q30.
    #[inline(always)]
    pub fn reciprocal_root(a: u32) -> u32 {
        u32::from(RECIPROCAL_ROOTS[(a >> 25) as usize - 32])
    }

    #[inline(always)]
    pub fn sqrt(x: f32) -> f32 {
        let bits = x.to_bits();
        if bits << 1 == 0 || bits == 0x7f80_0000 {
            return x;
        }
        if bits > 0x7f80_0000 {
            return f32::NAN;
        }
        let (e, m) = unpack(x);
        // From 1 to 4 in Q30, which leaves an even exponent.
        let a = m << (7 + (e & 1));
        let r = reciprocal_root(a);
        // An iteration of Newton's method, to Q16.
        let r = (r * ((3u32 << 30).wrapping_sub(r * r * (a >> 16)) >> 8)) >> 15;
        let s = ((a >> 16) * r) >> 15;
        let error = a.wrapping_sub(s * s) as i32;
        let s = ((s << 8) as i32 + (((error >> 6) * r as i32) >> 18)) as u32;
        // That is up to 2 too low. `s`, in Q23, is then off by one at most, which
        // what is left tells.
        let s = s + 1;
        let left = (a << 16).wrapping_sub(s.wrapping_mul(s)) as i32;
        let s = if left > s as i32 { s + 1 } else if left <= -(s as i32) { s - 1 } else { s };
        f32::from_bits(((((e >> 1) + 126) as u32) << 23) + s)
    }

    /// `m * 2^(e - 63)` to the nearest, from halves to the even one. The lowest
    /// bit of `m` stands for all below it.
    pub fn pack(negative: bool, m: u64, e: i32) -> f32 {
        let sign = u32::from(negative) << 31;
        if m == 0 {
            return f32::from_bits(sign);
        }
        let (m, is_inexact, zeros) = normalize(m);
        let mut m = m | u32::from(is_inexact);
        let mut biased = e - zeros as i32 + 126;
        if biased >= 254 {
            return f32::from_bits(sign | 0x7f80_0000);
        }
        if biased < 0 {
            let by = -biased;
            m = if by < 32 { m >> by | u32::from(m << (32 - by) != 0) } else { 1 };
            biased = 0;
        }
        let up = m >> 7 & 1 & u32::from(m & 0x17f != 0);
        f32::from_bits(sign | (((biased as u32) << 23) + (m >> 8) + up))
    }

    /// The exponent, and 24 bits with the top one set. For numbers but 0.
    #[inline(always)]
    pub fn unpack(x: f32) -> (i32, u32) {
        let bits = x.to_bits();
        let e = (bits >> 23 & 0xff) as i32;
        if e != 0 {
            return (e - 127, bits & 0x7f_ffff | 0x80_0000);
        }
        let zeros = leading_zeros(bits << 1) as i32 - 7;
        (-126 - zeros, (bits & 0x7f_ffff) << zeros)
    }

    pub fn mul_add(x: f32, y: f32, z: f32) -> f32 {
        let product_is_special = [x, y].map(size).iter().any(|&size| size == 0 || size >= INFINITY);
        if product_is_special {
            return x * y + z;
        }
        if size(z) >= INFINITY {
            return z;
        }
        if size(z) == 0 {
            // A product that is rounded to 0 keeps its sign.
            return x * y;
        }
        let ((ex, mx), (ey, my), (ez, mz)) = (unpack(x), unpack(y), unpack(z));
        let negative = x.is_sign_negative() != y.is_sign_negative();
        let product = (negative, ex + ey + 3, (u64::from(mx) * u64::from(my)) << 14);
        let addend = (z.is_sign_negative(), ez + 2, u64::from(mz) << 38);
        let (a, b) = if product.1 >= addend.1 { (product, addend) } else { (addend, product) };
        let shift = a.1 - b.1;
        let low = if shift < 64 { b.2 >> shift | u64::from(b.2 << ((64 - shift) & 63) != 0 && shift > 0) } else { 1 };
        if a.0 == b.0 {
            return pack(a.0, a.2 + low, a.1);
        }
        match a.2 >= low {
            true => pack(a.0 && a.2 != low, a.2 - low, a.1),
            false => pack(b.0, low - a.2, a.1),
        }
    }
}

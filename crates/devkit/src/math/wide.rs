/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Numbers with 32 bits of precision in integer registers, 8 more than `f32`
 * has, and the elementary functions of them. `Qn` is a fixed-point number with
 * n bits after the point.
 */

use super::round::bits::{leading_zeros, normalize, reciprocal_root};

/// `m * 2^(e - 31)`, where the top bit of `m` is set, or 0, with an `e` far below
/// that of any number.
#[derive(Clone, Copy, Debug)]
pub(super) struct Wide {
    pub m: u32,
    pub e: i32,
    pub negative: bool,
}

/// Whether the CPU has an instruction for the upper half of a product.
const LONG_PRODUCTS: bool = !cfg!(all(target_arch = "arm", not(target_feature = "v7")));

/// The upper half of the product, or up to 3 less without an instruction for it.
#[inline(always)]
pub(super) fn high(a: u32, b: u32) -> u32 {
    if LONG_PRODUCTS {
        return ((u64::from(a) * u64::from(b)) >> 32) as u32;
    }
    let (ah, al, bh, bl) = (a >> 16, a & 0xffff, b >> 16, b & 0xffff);
    ah * bh + ((ah * bl) >> 16) + ((al * bh) >> 16)
}

/// `high` for signed numbers.
#[inline(always)]
pub(super) fn high_signed(a: i32, b: i32) -> i32 {
    if LONG_PRODUCTS {
        return ((i64::from(a) * i64::from(b)) >> 32) as i32;
    }
    let (ah, al, bh, bl) = (a >> 16, a & 0xffff, b >> 16, b & 0xffff);
    ah * bh + ((ah * bl) >> 16) + ((al * bh) >> 16)
}

/// 0 for a shift by 32 or more.
#[inline(always)]
fn shift_right(x: u32, by: i32) -> u32 {
    if by < 32 { x >> by } else { 0 }
}

/// The polynomial with `coefficients` from the constant on, in Qn, at `x`, in
/// Q31. Each partial sum has to fit.
#[inline(always)]
pub(super) fn polynomial<const N: usize>(x: i32, coefficients: [i32; N]) -> i32 {
    let mut sum = coefficients[N - 1];
    let mut i = N - 1;
    while i > 0 {
        i -= 1;
        sum = coefficients[i] + (high_signed(sum, x) << 1);
    }
    sum
}

/// The polynomial of `x` whose coefficients, from the constant on, have
/// alternating signs. All in Q32 or, but for `x`, in Qn.
#[inline(always)]
pub(super) fn alternating<const N: usize>(x: u32, coefficients: [u32; N]) -> u32 {
    let mut sum = coefficients[N - 1];
    let mut i = N - 1;
    while i > 0 {
        i -= 1;
        sum = coefficients[i] - high(x, sum);
    }
    sum
}

pub(super) const ONE: Wide = Wide::constant(1 << 31, 0);
pub(super) const TWO: Wide = Wide::constant(1 << 31, 1);
/// π in Q30, or π/2 in Q31.
const PI_Q30: u32 = 0xc90f_daa2;
const TWO_OVER_PI: Wide = Wide::constant(0xa2f9_836e, -1);
pub(super) const LOG2_E: Wide = Wide::constant(0xb8aa_3b29, 0);
pub(super) const LOG10_E: Wide = Wide::constant(0xde5b_d8a9, -2);

impl Wide {
    pub const fn constant(m: u32, e: i32) -> Self {
        Self { m, e, negative: false }
    }

    /// `x` has to be finite.
    #[inline(always)]
    pub fn new(x: f32) -> Self {
        let bits = x.to_bits();
        let e = (bits >> 23 & 0xff) as i32;
        let negative = bits >> 31 != 0;
        if e == 0 {
            return Self::normalized(bits << 9, -127, negative);
        }
        Self { m: bits << 8 | 1 << 31, e: e - 127, negative }
    }

    /// `m * 2^(e - 31)` for any `m`.
    #[inline(always)]
    pub fn normalized(m: u32, e: i32, negative: bool) -> Self {
        if m == 0 {
            return Self { m, e: -1000, negative };
        }
        let zeros = leading_zeros(m);
        Self { m: m << zeros, e: e - zeros as i32, negative }
    }

    /// `normalized` for an `m` with the top bit or the next one set.
    #[inline(always)]
    pub fn normalized_once(m: u32, e: i32, negative: bool) -> Self {
        let short = m >> 31 ^ 1;
        Self { m: m << short, e: e - short as i32, negative }
    }

    /// `v` in Q`q`.
    #[inline(always)]
    pub fn fixed(v: i64, q: i32) -> Self {
        if v == 0 {
            return Self::normalized(0, 0, false);
        }
        let (m, _, zeros) = normalize(v.unsigned_abs());
        Self { m, e: 63 - q - zeros as i32, negative: v < 0 }
    }

    /// To the nearest.
    #[inline(always)]
    pub fn f32(self) -> f32 {
        let sign = u32::from(self.negative) << 31;
        let mut m = self.m;
        let mut biased = self.e + 126;
        if biased < 0 {
            m = shift_right(m, -biased);
            biased = 0;
        } else if biased >= 254 {
            return f32::from_bits(sign | 0x7f80_0000);
        }
        // The top bit of `m` adds the 1 that `biased` lacks, and what rounding
        // carries goes on into the exponent.
        f32::from_bits(sign | (((biased as u32) << 23) + (m >> 8) + (m >> 7 & 1)))
    }

    /// The absolute value in Q32, for numbers below 1.
    #[inline(always)]
    pub fn q32(self) -> u32 {
        shift_right(self.m, -1 - self.e)
    }

    /// The absolute value in Q31, for numbers up to 1.
    #[inline(always)]
    pub fn q31(self) -> i32 {
        self.half().q32().min(i32::MAX as u32) as i32
    }

    /// The absolute value in Q24, which is exact, for an `f32` from 1/2 to 256.
    #[inline(always)]
    fn q24(self) -> u32 {
        (self.m >> 8) << (self.e + 1)
    }

    /// The square in Q32, for numbers below 1.
    #[inline(always)]
    fn square_q32(self) -> u32 {
        shift_right(high(self.m, self.m), -2 - 2 * self.e)
    }

    #[inline(always)]
    pub fn abs(self) -> Self {
        Self { negative: false, ..self }
    }

    #[inline(always)]
    pub fn negate_if(self, negate: bool) -> Self {
        Self { negative: self.negative != negate, ..self }
    }

    #[inline(always)]
    pub fn half(self) -> Self {
        Self { e: self.e - 1, ..self }
    }

    #[inline(always)]
    pub fn double(self) -> Self {
        Self { e: self.e + 1, ..self }
    }

    #[inline(always)]
    pub fn mul(self, by: Self) -> Self {
        Self::normalized_once(high(self.m, by.m), self.e + by.e + 1, self.negative != by.negative)
    }

    #[inline]
    pub fn add(self, other: Self) -> Self {
        let is_larger = self.e > other.e || self.e == other.e && self.m >= other.m;
        let (a, b) = if is_larger { (self, other) } else { (other, self) };
        if a.negative != b.negative { a.sub_smaller(b) } else { a.add_smaller(b) }
    }

    #[inline(always)]
    pub fn sub(self, other: Self) -> Self {
        self.add(other.negate_if(true))
    }

    /// `self + other`, for an `other` that is not larger and has the same sign.
    #[inline(always)]
    pub fn add_smaller(self, other: Self) -> Self {
        let (m, carry) = self.m.overflowing_add(shift_right(other.m, self.e - other.e));
        if carry { Self { m: m >> 1 | 1 << 31, e: self.e + 1, ..self } } else { Self { m, ..self } }
    }

    /// `self - other` in size, with the sign of `self`, for an `other` that is not
    /// larger.
    #[inline(always)]
    pub fn sub_smaller(self, other: Self) -> Self {
        Self::normalized(self.m - shift_right(other.m, self.e - other.e), self.e, self.negative)
    }

    /// `by` must not be 0.
    #[inline(always)]
    pub fn div(self, by: Self) -> Self {
        // The reciprocal in Q32, first from the upper half of the divisor,
        // then with an iteration of Newton's method.
        let estimate = (u32::MAX / (by.m >> 16)) << 15;
        let error = (1u32 << 31).wrapping_sub(high(estimate, by.m)) as i32;
        let correction = high_signed((estimate >> 1) as i32, error << 2);
        let reciprocal = estimate.saturating_add_signed(correction);
        Self::normalized_once(high(self.m, reciprocal), self.e - by.e, self.negative != by.negative)
    }

    /// Of a number that is not negative.
    #[inline]
    pub fn sqrt(self) -> Self {
        if self.m == 0 {
            return self;
        }
        // From 1 to 4 in Q30, which leaves an even exponent.
        let odd = self.e & 1;
        let a = self.m >> (odd ^ 1);
        let r = reciprocal_root(a);
        // With d as 1 - a r^2, 1 / √a is r (1 + d/2 + 3/8 d^2), in Q16.
        let d = ((1 << 30) - (r * r * (a >> 16)) as i32) >> 14;
        let r = (r * ((2 << 16) + d + ((3 * d * d) >> 18)) as u32) >> 9;
        // The upper half of the root, in Q15, and what is left below it.
        let s = ((a >> 16) * r) >> 15;
        let left = a.wrapping_sub(s * s) as i32;
        let m = (s << 16).wrapping_add_signed(high_signed(left << 10, (r << 6) as i32));
        Self { m: m.max(1 << 31), e: (self.e - odd) >> 1, negative: false }
    }
}

/// The bits of 2/π, after 64 zeros.
static TWO_OVER_PI_BITS: [u32; 9] =
    [0, 0, 0xa2f9_836e, 0x4e44_1529, 0xfc27_57d1, 0xf534_ddc0, 0xdb62_9599, 0x3c43_9041, 0xfe51_63ab];

/// The multiple of π/2 that is nearest to `|x|`, modulo 4, and what `|x|` is
/// beyond it, in units of π/2. `x` has to have the precision of an `f32`.
#[inline(always)]
pub(super) fn quadrant(x: Wide) -> (u32, Wide) {
    if x.e < -1 {
        return (0, x.abs().mul(TWO_OVER_PI));
    }
    if x.e < 8 {
        // Times 2/π in Q70, of which bits above these only add multiples of 4.
        let x = x.q24();
        let turns = (u64::from(x.wrapping_mul(0x28)) << 32)
            .wrapping_add(u64::from(x) * 0xbe60_db93)
            .wrapping_add(u64::from(high(x, 0x9105_4a7f)));
        return split_quadrants(turns);
    }
    // Bits of 2/π before these only add multiples of 4.
    let first = (x.e + 31) as usize;
    let (word, bit) = (first / 32, first % 32);
    let bits = |i: usize| {
        let high = TWO_OVER_PI_BITS[(word + i) % 9];
        if bit == 0 { high } else { high << bit | TWO_OVER_PI_BITS[(word + i + 1) % 9] >> (32 - bit) }
    };
    let turns = (u64::from(x.m.wrapping_mul(bits(0))) << 32)
        .wrapping_add(u64::from(x.m) * u64::from(bits(1)))
        .wrapping_add(u64::from(high(x.m, bits(2))));
    split_quadrants(turns)
}

/// `quadrant` for `turns / 2^62` times π/2.
#[inline(always)]
fn split_quadrants(turns: u64) -> (u32, Wide) {
    let quadrant = turns.wrapping_add(1 << 61) >> 62;
    (quadrant as u32, Wide::fixed(turns.wrapping_sub(quadrant << 62) as i64, 62))
}

/// Of `y` times π/2, for `y` up to 1/2.
#[inline(always)]
pub(super) fn sin_quarter(y: Wide) -> Wide {
    let s = y.square_q32();
    let p = 0x0a33_5dd6 - high(s, 0x0099_654e - high(s, 0x0005_2f20));
    y.mul(Wide::constant(0xc90f_daa2 - high(s, 0x52ae_f396 - high(s, p)), 0))
}

/// Of `y` times π/2, for `y` up to 1/2.
#[inline(always)]
pub(super) fn cos_quarter(y: Wide) -> Wide {
    let s = y.square_q32();
    let p = 0x02ab_a774 - high(s, 0x001e_1e7d - high(s, 0x0000_d077));
    Wide::normalized_once((1 << 31) - high(s, 0x9de9_e64e - high(s, 0x2078_3e0f - high(s, p))), 0, false)
}

#[inline]
pub(super) fn sin(x: Wide) -> Wide {
    let (quadrant, y) = quadrant(x);
    let result = if quadrant & 1 == 0 { sin_quarter(y) } else { cos_quarter(y) };
    result.negate_if(x.negative != (quadrant & 2 != 0))
}

#[inline]
pub(super) fn cos(x: Wide) -> Wide {
    let (quadrant, y) = quadrant(x);
    let result = if quadrant & 1 == 0 { cos_quarter(y) } else { sin_quarter(y) };
    result.negate_if((quadrant + 1) & 2 != 0)
}

#[inline]
pub(super) fn sin_cos(x: Wide) -> (Wide, Wide) {
    let (quadrant, y) = quadrant(x);
    let (sin, cos) = (sin_quarter(y), cos_quarter(y));
    let (sin, cos) = if quadrant & 1 == 0 { (sin, cos) } else { (cos, sin) };
    (sin.negate_if(x.negative != (quadrant & 2 != 0)), cos.negate_if((quadrant + 1) & 2 != 0))
}

#[inline]
pub(super) fn tan(x: Wide) -> Wide {
    let (sin, cos) = sin_cos(x);
    sin.div(cos)
}

/// `v` in Q30, for `v` from 1/2 on.
#[inline(always)]
fn from_q30(v: u32) -> Wide {
    let short = u32::from(v < 1 << 31) + u32::from(v < 1 << 30);
    Wide::constant(v << short, 1 - short as i32)
}

/// The angle of (`x`, `y`), neither of which may be 0.
#[inline]
pub(super) fn atan2(y: Wide, x: Wide) -> Wide {
    let steep = (y.e, y.m) > (x.e, x.m);
    let (short, long) = if steep { (x, y) } else { (y, x) };
    let ratio = short.abs().div(long.abs());
    let s = if ratio.e < 0 { ratio.square_q32() } else { u32::MAX };
    let p = alternating(
        s,
        [
            0x5555_500e, 0x3332_4ec8, 0x2484_deed, 0x1c0d_27ea, 0x158d_c66a, 0x0ee8_757f, 0x080d_7b6b, 0x02d5_1edd,
            0x0077_bfa7,
        ],
    );
    let angle = ratio.mul(Wide::normalized_once((1 << 31) - (high(s, p) >> 1), 0, false));
    if !steep && !x.negative {
        return Wide { negative: y.negative, ..angle };
    }
    // In Q30.
    let angle = angle.q32() >> 2;
    let angle = if steep { (PI_Q30 >> 1) - angle } else { angle };
    let angle = if x.negative { PI_Q30 - angle } else { angle };
    Wide { negative: y.negative, ..from_q30(angle) }
}

/// asin(x) / x of `s`, which is x^2 in Q32, for `x` up to 1/2.
#[inline(always)]
fn asin_ratio(s: u32) -> Wide {
    let mut sum = 0x0ace_d0ae;
    for c in [0x062e_8cb3, 0x0ba4_6280, 0x1330_14f1, 0x2aaa_b94e] {
        sum = c + high(s, sum);
    }
    Wide::constant((1 << 31) + (high(s, sum) >> 1), 0)
}

/// asin(√((1 - |x|) / 2)), for `x` from 1/2 to 1.
#[inline(always)]
fn asin_of_rest(x: Wide) -> Wide {
    // 1 - |x| in Q32, which is exact and, for 1, 0.
    let rest = (x.m << (x.e + 1)).wrapping_neg();
    Wide::normalized(rest, -2, false).sqrt().mul(asin_ratio(rest >> 1))
}

/// For `x` between -1 and 1.
#[inline]
pub(super) fn asin(x: Wide) -> Wide {
    if x.e < -1 {
        return x.mul(asin_ratio(x.square_q32()));
    }
    // π/2 less twice that, in Q31.
    Wide::normalized_once(PI_Q30 - asin_of_rest(x).q32(), 0, x.negative)
}

/// For `x` between -1 and 1.
#[inline]
pub(super) fn acos(x: Wide) -> Wide {
    if x.e < -1 {
        let angle = x.mul(asin_ratio(x.square_q32())).q32() >> 2;
        return from_q30(if x.negative { (PI_Q30 >> 1) + angle } else { (PI_Q30 >> 1) - angle });
    }
    let half = asin_of_rest(x);
    if x.negative { from_q30(PI_Q30 - (half.q32() >> 1)) } else { half.double() }
}

/// 2^(i/16) in Q31.
static POWERS: [u32; 16] = [
    0x8000_0000, 0x85aa_c368, 0x8b95_c1e4, 0x91c3_d374, 0x9837_f052, 0x9ef5_3261, 0xa5fe_d6aa, 0xad58_3eea,
    0xb504_f334, 0xbd08_a39f, 0xc567_2a11, 0xce24_8c15, 0xd744_fccb, 0xe0cc_deec, 0xeac0_c6e8, 0xf525_7d15,
];

/// 2 to the power of a number in Q32.
#[inline(always)]
pub(super) fn power_of_2(x: i64) -> Wide {
    let fraction = x as u32;
    let r = fraction & 0x0fff_ffff;
    let p = high(r, 0xb172_17f2 + high(r, 0x3d7f_7fc4 + high(r, 0x0e34_ce98 + high(r, 0x0283_cdd6))));
    let power = POWERS[(fraction >> 28) as usize];
    Wide::constant(power + high(power, p), (x >> 32) as i32)
}

/// `x` in Q32, or what is as good as an infinity to `power_of_2`.
#[inline(always)]
pub(super) fn exponent(x: Wide) -> i64 {
    let v = if x.e < -1 {
        i64::from(x.q32())
    } else if x.e < 8 {
        i64::from(x.q24()) << 8
    } else {
        1 << 42
    };
    if x.negative { -v } else { v }
}

/// e to the power of `x`, which has to have the precision of an `f32`.
#[inline(always)]
pub(super) fn exp(x: Wide) -> Wide {
    let v = if x.e < -1 {
        i64::from(high(x.double().q32(), LOG2_E.m))
    } else if x.e < 8 {
        // Times log2 e in Q40.
        let x = x.q24();
        i64::from(x) * 0x171 + i64::from(high(x, 0x5476_52b8))
    } else {
        1 << 42
    };
    power_of_2(if x.negative { -v } else { v })
}

/// e to the power of `x * y`, of which all bits count.
#[inline(always)]
pub(super) fn exp_of_product(x: Wide, y: Wide) -> Wide {
    let product = u64::from(x.m) * u64::from(y.m);
    let upper = Wide { m: (product >> 32) as u32, e: x.e + y.e + 1, negative: x.negative != y.negative };
    exp_long(upper, product as u32)
}

/// `exp`, with 32 more bits of `x` below those that it has.
#[inline(always)]
fn exp_long(x: Wide, below: u32) -> Wide {
    if x.e >= 9 {
        return power_of_2(if x.negative { -1 << 42 } else { 1 << 42 });
    }
    // log2 e in Q63, as 32 bits would not do for large `x`.
    let product =
        u64::from(x.m) * 0xb8aa_3b29 + u64::from(high(x.m, 0x5c17_f0bc)) + u64::from(high(below, 0xb8aa_3b29));
    let v = if x.e < -33 { 0 } else { (product >> (30 - x.e)) as i64 };
    power_of_2(if x.negative { -v } else { v })
}

/// For each 16th from 1 to 2, 256 times about the reciprocal `r` of its middle,
/// and -ln(r/256) in Q39, less ln 2 from the 8th on.
static LOGARITHMS: [(u32, i64); 16] = [
    (256, 0),
    (234, 49_399_039_349),
    (221, 80_822_209_670),
    (210, 108_890_086_647),
    (200, 135_712_763_059),
    (191, 161_025_685_945),
    (182, 187_560_607_410),
    (174, -168_788_798_162),
    (167, -146_215_007_068),
    (161, -126_099_745_615),
    (155, -105_220_433_185),
    (149, -83_516_727_326),
    (144, -64_751_908_629),
    (139, -45_323_886_467),
    (134, -25_184_058_764),
    (128, 0),
];

/// ln(1 + z) / z - 1 in Q34, for `z` in Q35 from -1/32 to 1/16.
#[inline(always)]
fn logarithm_excess(z: i32) -> i32 {
    let mut sum = -0x1414_d201;
    for c in [0x19a0_9a26, -0x2000_a592, 0x2aaa_aa18, -0x3fff_ffef] {
        sum = c + (high_signed(sum, z) >> 3);
    }
    high_signed(sum, z)
}

/// ln(1 + z) for `z` from -1/32 to 1/16.
#[inline]
fn ln_1p_small(z: Wide) -> Wide {
    let fixed = shift_right(z.m, -4 - z.e) as i32;
    let excess = logarithm_excess(if z.negative { -fixed } else { fixed });
    // z + z * excess, whose signs differ if `z` is above 0.
    let difference = high(z.m, excess.unsigned_abs() << 2) >> 4;
    if z.negative {
        let (m, carry) = z.m.overflowing_add(difference);
        return if carry { Wide { m: m >> 1 | 1 << 31, e: z.e + 1, ..z } } else { Wide { m, ..z } };
    }
    Wide::normalized_once(z.m - difference, z.e, false)
}

/// Of a number above 0.
#[inline(always)]
pub(super) fn ln(x: Wide) -> Wide {
    let i = x.m >> 27 & 15;
    let e = x.e + i32::from(i >= 7);
    let (r, logarithm) = LOGARITHMS[i as usize];
    // `x` is 2^e (1 + z) 256/r.
    let z = (((x.m >> 8) * r).wrapping_sub(1 << 31) << 4).wrapping_add(((x.m & 0xff) * r) >> 4) as i32;
    if e == 0 && logarithm == 0 {
        let z = Wide::normalized(z.unsigned_abs(), -4, z < 0);
        return ln_1p_small(z);
    }
    let correction = high_signed(z, logarithm_excess(z) << 1);
    let sum = ((i64::from(e) * 0xb172_17f8) << 7) + logarithm + (i64::from(z) << 4) + (i64::from(correction) << 1);
    Wide::fixed(sum, 39)
}

/// ln(1 + x) for `x` above -1.
#[inline]
pub(super) fn ln_1p(x: Wide) -> Wide {
    if x.e < if x.negative { -5 } else { -4 } { ln_1p_small(x) } else { ln(ONE.add(x)) }
}

/// e^x - 1, for an `x` with the precision of an `f32`.
#[inline]
pub(super) fn exp_m1(x: Wide) -> Wide {
    if x.e >= -2 {
        let power = exp(x);
        return if x.negative { ONE.sub_smaller(power).negate_if(true) } else { power.sub_smaller(ONE) };
    }
    let fixed = x.q32() as i32;
    let fixed = if x.negative { -fixed } else { fixed };
    let sum = polynomial(
        fixed >> 1,
        [0x4000_0000, 0x1555_5559, 0x0555_5556, 0x0111_1095, 0x002d_82c3, 0x0006_8669, 0x0000_d0cd],
    );
    x.mul(Wide::normalized_once((1u32 << 31).wrapping_add_signed(high_signed(sum, fixed)), 0, false))
}

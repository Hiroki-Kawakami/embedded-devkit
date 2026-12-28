/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Functions of `Wide` that combine the elementary ones.
 */

use super::wide::{
    self, ONE, TWO, Wide, alternating, cos_quarter, exp, exp_m1, high, high_signed, ln, ln_1p, polynomial, sin_quarter,
};

#[inline]
pub(super) fn sinh(x: Wide) -> Wide {
    if x.e < 0 {
        let s = x.mul(x).q32();
        let mut sum = 0x37;
        for c in [0x171d, 0x0006_8069, 0x0111_1111, 0x1555_5555, 1 << 31] {
            sum = c + high(sum, s);
        }
        return x.mul(Wide::constant(sum, 0));
    }
    let power = exp(x.abs());
    power.sub_smaller(ONE.div(power)).half().negate_if(x.negative)
}

#[inline]
pub(super) fn cosh(x: Wide) -> Wide {
    let power = exp(x.abs());
    power.add_smaller(ONE.div(power)).half()
}

/// For `x` up to 10.
#[inline]
pub(super) fn tanh(x: Wide) -> Wide {
    let twice = x.abs().double();
    let result = if twice.e >= -1 {
        let power = exp(twice);
        power.sub_smaller(ONE).div(power.add_smaller(ONE))
    } else {
        let excess = exp_m1(twice);
        excess.div(TWO.add_smaller(excess))
    };
    result.negate_if(x.negative)
}

#[inline]
pub(super) fn asinh(x: Wide) -> Wide {
    let a = x.abs();
    let x2 = a.mul(a);
    let root = ONE.add(x2).sqrt();
    let result =
        if x.e >= -1 { ln(root.add_smaller(a)) } else { ln_1p(a.add_smaller(x2.div(root.add_smaller(ONE)))) };
    result.negate_if(x.negative)
}

/// For `x` from 1 on.
#[inline]
pub(super) fn acosh(x: Wide) -> Wide {
    if x.e > 0 {
        return ln(x.add_smaller(x.mul(x).sub_smaller(ONE).sqrt()));
    }
    // √(x^2 - 1) is √(t (x + 1)).
    let t = x.sub_smaller(ONE);
    ln_1p(t.mul(x.add_smaller(ONE)).sqrt().add_smaller(t))
}

/// For `x` between -1 and 1.
#[inline]
pub(super) fn atanh(x: Wide) -> Wide {
    let a = x.abs();
    let rest = ONE.sub_smaller(a);
    let twice = if x.e >= -2 { ln(ONE.add_smaller(a).div(rest)) } else { ln_1p(a.double().div(rest)) };
    twice.half().negate_if(x.negative)
}

/// Of any `f32` but 0.
#[inline]
pub(super) fn cbrt(x: Wide) -> Wide {
    /// The cube roots of 1, 2 and 4 in Q31, and one more, for an index of 2 bits.
    static ROOTS: [u32; 4] = [0x8000_0000, 0xa145_17cc, 0xcb2f_f52a, 0];
    // A division by 3 for numbers up to 512.
    const BASE: i32 = 64;
    let e = (x.e + 3 * BASE) as u32;
    let third = (e * 171) >> 9;
    // About the reciprocal of the root of the mantissa, in Q32.
    let y = alternating(x.m << 1, [0xffef_6a15, 0x5302_7c97, 0x2afe_843c, 0x0cc8_a68c]);
    let root = high(x.m, high(y, y));
    // With d as 1 - root * y, the root is that times (1 - d)^(-2/3).
    let d = (1u32 << 31).wrapping_sub(high(root, y)) as i32;
    let factor = 0x5555_5555 + high_signed(d << 1, 0x471c_71c7);
    let correction = high_signed((root >> 1) as i32, high_signed(d << 3, factor));
    let m = root.wrapping_add_signed(correction).max(1 << 31);
    let root = Wide { m, e: third as i32 - BASE, negative: x.negative };
    root.mul(Wide::constant(ROOTS[(e - 3 * third) as usize & 3], 0))
}

#[inline]
pub(super) fn hypot(x: Wide, y: Wide) -> Wide {
    x.mul(x).add(y.mul(y)).sqrt()
}

/// For `x` between -1 and 1.
#[inline]
pub(super) fn erf_small(x: Wide) -> Wide {
    let s = x.mul(x).q32();
    let mut sum = 0x0000_08e4;
    for c in [0x74b4, 0x0003_eb08, 0x001b_fe20, 0x00ab_2c4a, 0x0370_5978, 0x0e71_7906, 0x3024_e8d6, 0x906e_ba82] {
        sum = c - high(sum, s);
    }
    x.mul(Wide::normalized_once(sum, 0, false))
}

/// The complement of the error function, for `x` from 1 to 10.5.
#[inline]
pub(super) fn erfc_large(x: Wide) -> Wide {
    let t = ONE.div(ONE.add(x.half()));
    let sum = polynomial(
        t.q31(),
        [
            0x120d_dbea, 0x120d_37ce, 0x0fd5_ab53, 0x0af3_1c31, 0x074b_2c76, -0x07d8_d5f5, 0x1095_9500, -0x278b_c09b,
            0x27cf_4461, -0x1298_d8eb, 0x0369_2141,
        ],
    );
    let power = wide::exp_of_product(x, x.negate_if(true));
    // `sum` is from 0.28 to 0.65 in Q30.
    power.mul(t).mul(Wide::normalized_once((sum as u32) << 2, -1, false))
}

/// Splits `x`, below 40, into `z` from 0 to 1 and Γ(x) / Γ(1 + z), of which the
/// second tells whether that is the reciprocal.
fn reduce(x: Wide) -> (Wide, Wide, bool) {
    let mut product = ONE;
    let mut x = x;
    if !x.negative && x.e >= 0 {
        while x.e >= 1 {
            x = x.sub_smaller(ONE);
            product = product.mul(x);
        }
        return (x.sub_smaller(ONE), product, false);
    }
    while x.negative {
        product = product.mul(x);
        x = x.add(ONE);
    }
    (x, product.mul(x), true)
}

/// 1 / Γ(1 + z) for `z` from 0 to 1.
fn reciprocal_gamma(z: Wide) -> Wide {
    let sum = polynomial(
        z.q31(),
        [
            0x4000_0000, 0x24f1_19fb, -0x29f9_e84a, -0x02b0_2789, 0x0aa8_6e88, -0x02b2_b709, -0x009f_9764, 0x007a_03a2,
            -0x0017_beb4, 0x1f4c, 0x7182,
        ],
    );
    Wide::normalized_once((sum as u32) << 1, 0, false)
}

/// For `x` from -50 to 40, but whole numbers up to 0.
#[inline]
pub(super) fn gamma(x: Wide) -> Wide {
    let (z, product, below) = reduce(x);
    let reciprocal = reciprocal_gamma(z);
    if below { ONE.div(reciprocal.mul(product)) } else { product.div(reciprocal) }
}

/// ln Γ(1 + z) for `z` from 0 to 1.
fn ln_gamma_near(z: Wide) -> Wide {
    let sum = polynomial(
        z.q31(),
        [
            0x49e2_33f2, -0x1f64_6596, 0x13e5_44ce, -0x0ebd_16a4, 0x0bce_0496, -0x09e1_8fe6, 0x0874_3f28,
            -0x072e_b2b3, 0x05c4_7b9d, -0x0413_55ea, 0x0253_540a, -0x00f8_1def, 0x0041_95ef, -0x0008_2359,
        ],
    );
    z.mul(ONE.sub_smaller(z)).mul(Wide::normalized(sum as u32, 0, true))
}

/// ln |Γ(x)|, and whether Γ(x) is negative. Not for whole numbers up to 0.
pub(super) fn ln_gamma(x: Wide) -> (Wide, bool) {
    if x.e < 3 {
        let (z, product, below) = reduce(x);
        // In this order, 1 and 2 give 0 and not -0.
        return (ln(product.abs()).negate_if(below).add(ln_gamma_near(z)), product.negative);
    }
    if x.negative {
        // Γ(x) Γ(-x) = -π / (x sin πx)
        const LN_PI: Wide = Wide::constant(0x9286_8247, 0);
        let a = x.abs();
        let whole = a.m >> (31 - a.e);
        let rest = a.sub(Wide::normalized(whole, 31, false));
        let y = if rest.e == -1 { ONE.sub(rest) } else { rest }.double();
        let sin = if y.e < -1 { sin_quarter(y) } else { cos_quarter(ONE.sub(y)) };
        return (LN_PI.sub(ln(a.mul(sin))).sub(ln_gamma(a).0), whole & 1 == 0);
    }
    const HALF_LN_TAU: Wide = Wide::constant(0xeb3f_8e44, -1);
    const TWELFTH: Wide = Wide::constant(0xaaaa_aaab, -4);
    const THIRTIETH: Wide = Wide::constant(0x8888_8889, -5);
    let r = ONE.div(x);
    let tail = r.mul(TWELFTH).mul(ONE.sub(r.mul(r).mul(THIRTIETH)));
    (x.sub(ONE.half()).mul(ln(x)).sub(x).add(HALF_LN_TAU).add(tail), false)
}

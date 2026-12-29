/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What `core` lacks of the functions of `f32`, with the names that `std` has for
 * them (docs/math.md).
 */

pub mod arithmetic;
mod edges;
mod fast;
mod float;
mod parts;
mod product;
mod round;
mod special;
#[cfg(test)]
mod tests;
mod wide;

pub use fast::{atan2_fast, cos_fast, exp_fast, exp2_fast, log2_fast, powf_fast, sin_cos_fast, sin_fast};
pub use parts::{frexp, ilogb, ldexp, modf, remainder, remquo};
pub use product::mulh;
pub use round::{ceil, floor, mul_add, round, round_ties_even, round_to_i32, sqrt, trunc};

/// Whether the CPU has instructions for `f32`.
const HAS_FPU: bool = cfg!(any(target_feature = "f", target_feature = "vfp2sp", not(target_os = "none")));

/// Defines each function as a weak symbol, `devkit_math_<name>`, that an arch or
/// a SoC can define, too, to replace it.
macro_rules! link {
    ($($name:ident = $symbol:ident($($x:ident),*) $(-> $result:ty)?: $default:expr;)*) => {
        mod linked {
            use super::*;

            $(
                #[inline(always)]
                pub(super) fn $name($($x: f32),*) -> link!(@result $($result)?) {
                    $symbol($($x),*).into()
                }

                #[cfg_attr(target_os = "none", linkage = "weak", unsafe(no_mangle))]
                extern "C" fn $symbol($($x: f32),*) -> link!(@returned $($result)?) {
                    $default($($x),*).into()
                }
            )*
        }
    };
    (@result) => { f32 };
    (@result $result:ty) => { $result };
    (@returned) => { f32 };
    (@returned $result:ty) => { Pair };
}

/// `(f32, f32)` in C's layout.
#[repr(C)]
struct Pair(f32, f32);

impl From<(f32, f32)> for Pair {
    fn from(pair: (f32, f32)) -> Self {
        Self(pair.0, pair.1)
    }
}

impl From<Pair> for (f32, f32) {
    fn from(pair: Pair) -> Self {
        (pair.0, pair.1)
    }
}

macro_rules! by_fpu {
    ($name:ident) => {
        if HAS_FPU { float::$name } else { edges::$name }
    };
}

link! {
    sin = devkit_math_sin(x): by_fpu!(sin);
    cos = devkit_math_cos(x): by_fpu!(cos);
    sin_cos = devkit_math_sin_cos(x) -> (f32, f32): by_fpu!(sin_cos);
    tan = devkit_math_tan(x): by_fpu!(tan);
    atan2 = devkit_math_atan2(y, x): by_fpu!(atan2);
    exp = devkit_math_exp(x): by_fpu!(exp);
    exp2 = devkit_math_exp2(x): by_fpu!(exp2);
    ln = devkit_math_ln(x): by_fpu!(ln);
    log2 = devkit_math_log2(x): by_fpu!(log2);
    log10 = devkit_math_log10(x): by_fpu!(log10);
    powf = devkit_math_powf(x, y): edges::powf;
    sqrt = devkit_math_sqrt(x): round::bits::sqrt;
    mul_add = devkit_math_mul_add(x, y, z): round::bits::mul_add;
    asin = devkit_math_asin(x): by_fpu!(asin);
    acos = devkit_math_acos(x): by_fpu!(acos);
    sinh = devkit_math_sinh(x): by_fpu!(sinh);
    cosh = devkit_math_cosh(x): by_fpu!(cosh);
    tanh = devkit_math_tanh(x): by_fpu!(tanh);
    asinh = devkit_math_asinh(x): by_fpu!(asinh);
    acosh = devkit_math_acosh(x): by_fpu!(acosh);
    atanh = devkit_math_atanh(x): by_fpu!(atanh);
    exp_m1 = devkit_math_exp_m1(x): by_fpu!(exp_m1);
    ln_1p = devkit_math_ln_1p(x): by_fpu!(ln_1p);
    cbrt = devkit_math_cbrt(x): by_fpu!(cbrt);
    hypot = devkit_math_hypot(x, y): by_fpu!(hypot);
    erf = devkit_math_erf(x): by_fpu!(erf);
    erfc = devkit_math_erfc(x): by_fpu!(erfc);
    gamma = devkit_math_gamma(x): edges::gamma;
}

/// What the compiler calls for `%`.
#[cfg(target_os = "none")]
#[linkage = "weak"]
#[unsafe(no_mangle)]
extern "C" fn fmodf(x: f32, y: f32) -> f32 {
    parts::fmod(x, y)
}

macro_rules! functions {
    ($($(#[$attribute:meta])* $name:ident($($x:ident),*) $(-> $result:ty)?;)*) => {
        $(
            $(#[$attribute])*
            #[inline(always)]
            pub fn $name($($x: f32),*) -> link!(@result $($result)?) {
                linked::$name($($x),*)
            }
        )*
    };
}

functions! {
    /// Of an angle in radians.
    sin(x);
    /// Of an angle in radians.
    cos(x);
    /// The sine and the cosine of an angle in radians, in less time than both
    /// alone.
    sin_cos(x) -> (f32, f32);
    /// Of an angle in radians.
    tan(x);
    /// From -π/2 to π/2.
    asin(x);
    /// From 0 to π.
    acos(x);
    /// The angle of the point (`x`, `y`), from -π to π.
    atan2(y, x);
    sinh(x);
    cosh(x);
    tanh(x);
    asinh(x);
    acosh(x);
    atanh(x);
    /// e to the power of `x`.
    exp(x);
    /// 2 to the power of `x`.
    exp2(x);
    /// `exp(x) - 1`, also precise for `x` near 0.
    exp_m1(x);
    /// The natural logarithm.
    ln(x);
    log2(x);
    log10(x);
    /// `ln(1 + x)`, also precise for `x` near 0.
    ln_1p(x);
    /// `x` to the power of `y`. NaN for `x` below 0 unless `y` is a whole number.
    powf(x, y);
    /// The cube root.
    cbrt(x);
    /// The length of (`x`, `y`), also where the squares are out of range.
    hypot(x, y);
    /// The error function.
    erf(x);
    /// `1 - erf(x)`, also precise for large `x`.
    erfc(x);
    /// The factorial of `x - 1`, also between whole numbers.
    gamma(x);
}

/// From -π/2 to π/2.
#[inline(always)]
pub fn atan(x: f32) -> f32 {
    atan2(x, 1.0)
}

/// The natural logarithm of `|gamma(x)|`, and the sign of `gamma(x)`, 1 or -1.
/// Below 0, only the absolute error is small, as the result crosses 0 between
/// whole numbers.
pub fn ln_gamma(x: f32) -> (f32, i32) {
    edges::ln_gamma(x)
}

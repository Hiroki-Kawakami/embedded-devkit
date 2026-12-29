/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

/// The upper 32 bits of `a * b`, for fixed-point numbers.
#[cfg(not(all(target_arch = "arm", not(target_feature = "v7"))))]
#[inline(always)]
pub fn mulh(a: i32, b: i32) -> i32 {
    ((i64::from(a) * i64::from(b)) >> 32) as i32
}

/// The upper 32 bits of `a * b`, for fixed-point numbers.
// In assembly, as the compiler makes a call to `__aeabi_lmul` of any Rust for it,
// which multiplies 64 bits and takes three times as long.
#[cfg(all(target_arch = "arm", not(target_feature = "v7")))]
#[inline(always)]
pub fn mulh(a: i32, b: i32) -> i32 {
    let high;
    unsafe {
        core::arch::asm!(
            "uxth {al}, {a}",
            "asrs {a}, {a}, #16",
            "uxth {bl}, {b}",
            "asrs {b}, {b}, #16",
            "mov {low}, {al}",
            "muls {low}, {bl}",
            "muls {bl}, {a}",
            "lsrs {low}, {low}, #16",
            "adds {bl}, {bl}, {low}",
            "muls {al}, {b}",
            "uxth {low}, {bl}",
            "adds {al}, {al}, {low}",
            "muls {a}, {b}",
            "asrs {bl}, {bl}, #16",
            "adds {a}, {a}, {bl}",
            "asrs {al}, {al}, #16",
            "adds {a}, {a}, {al}",
            a = inout(reg) a => high,
            b = inout(reg) b => _,
            al = out(reg) _,
            bl = out(reg) _,
            low = out(reg) _,
            options(pure, nomem, nostack),
        );
    }
    high
}

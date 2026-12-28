/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the compiler calls to divide, with the dividers of SIO (RP2040 datasheet,
 * 2.3.1.5).
 */

use core::arch::{asm, global_asm};

use devkit::code;
use devkit::math::arithmetic;

use crate::regs::SIO;

const BASE: usize = SIO.div_udividend().address();

/// Divides on the core's divider. `$registers` is that of the dividend, which the
/// one of the divisor follows.
macro_rules! divide {
    ($n:expr, $d:expr, $registers:expr) => {{
        let (quotient, remainder);
        // With interrupts off, as handlers and other threads use the divider,
        // too, and the thread could go on on the other core.
        unsafe {
            asm!(
                "mrs {primask}, PRIMASK",
                "cpsid i",
                "str {n}, [{base}, #{dividend}]",
                "str {d}, [{base}, #{divisor}]",
                // The result takes 8 cycles.
                "b 2f",
                "2: b 2f",
                "2: b 2f",
                "2: b 2f",
                "2:",
                "ldr {d}, [{base}, #{remainder}]",
                "ldr {n}, [{base}, #{quotient}]",
                "msr PRIMASK, {primask}",
                base = in(reg) BASE,
                n = inout(reg) $n => quotient,
                d = inout(reg) $d => remainder,
                primask = out(reg) _,
                dividend = const $registers.address() - BASE,
                divisor = const $registers.address() - BASE + 4,
                remainder = const SIO.div_remainder().address() - BASE,
                quotient = const SIO.div_quotient().address() - BASE,
                options(pure, nomem, nostack, preserves_flags),
            )
        };
        (quotient, remainder)
    }};
}

#[inline(always)]
fn divide(n: u32, d: u32) -> (u32, u32) {
    divide!(n, d, SIO.div_udividend())
}

#[inline(always)]
fn divide_signed(n: i32, d: i32) -> (i32, i32) {
    divide!(n, d, SIO.div_sdividend())
}

#[code(division)]
#[unsafe(no_mangle)]
extern "C" fn __aeabi_uidiv(n: u32, d: u32) -> u32 {
    divide(n, d).0
}

/// The quotient in R0 and the remainder in R1.
#[code(division)]
#[unsafe(no_mangle)]
extern "C" fn __aeabi_uidivmod(n: u32, d: u32) -> u64 {
    let (quotient, remainder) = divide(n, d);
    join(remainder, quotient)
}

#[code(division)]
#[unsafe(no_mangle)]
extern "C" fn __aeabi_idiv(n: i32, d: i32) -> i32 {
    divide_signed(n, d).0
}

/// Of `f32`, by their bits.
#[code(division)]
extern "C" fn divide_any_floats(a: u32, b: u32) -> u32 {
    arithmetic::div(a, b, divide)
}

// Leaves numbers and results that are or may be below 2^-126 or not finite to
// `divide_any_floats`.
global_asm!(
    ".macro digit",
    "mrs r7, PRIMASK",
    "cpsid i",
    "str r0, [r3, #{dividend}]",
    "str r1, [r3, #{divisor}]",
    "b 9f",
    "9: b 9f",
    "9: b 9f",
    "9: b 9f",
    "9:",
    "ldr r0, [r3, #{remainder}]",
    "ldr r6, [r3, #{quotient}]",
    "msr PRIMASK, r7",
    "lsls r5, #8",
    "orrs r5, r6",
    ".endm",
    ".section .code.division.__aeabi_fdiv, \"ax\"",
    ".global __aeabi_fdiv",
    ".type __aeabi_fdiv, %function",
    ".thumb_func",
    "__aeabi_fdiv:",
    "push {{r4-r7}}",
    "lsls r2, r0, #1",
    "lsrs r2, #24",
    "lsls r3, r1, #1",
    "lsrs r3, #24",
    "subs r4, r2, #1",
    "cmp r4, #254",
    "bhs 2f",
    "subs r4, r3, #1",
    "cmp r4, #254",
    "bhs 2f",
    "subs r2, r3",
    "adds r2, #125",
    "cmp r2, #253",
    "bhs 2f",
    "movs r3, r0",
    "eors r3, r1",
    "lsrs r3, #31",
    "lsls r3, #31",
    "mov r12, r3",
    // The fractions, of 24 bits.
    "movs r3, #128",
    "lsls r3, #16",
    "lsls r0, #9",
    "lsrs r0, #9",
    "orrs r0, r3",
    "lsls r1, #9",
    "lsrs r1, #9",
    "orrs r1, r3",
    "cmp r0, r1",
    "blo 1f",
    "adds r2, #1",
    "b 3f",
    "1:",
    "lsls r0, #1",
    // 25 bits of the quotient, the first of which is 1.
    "3:",
    "subs r0, r1",
    "movs r5, #1",
    "ldr r3, ={base}",
    "lsls r0, #8",
    "digit",
    "lsls r0, #8",
    "digit",
    "lsls r0, #8",
    "digit",
    // The last one rounds it, as a quotient is never in the middle of two
    // numbers. The first one adds 1 to the exponent.
    "lsls r2, #23",
    "lsrs r5, #1",
    "adcs r5, r2",
    "mov r0, r12",
    "orrs r0, r5",
    "pop {{r4-r7}}",
    "bx lr",
    "2:",
    "pop {{r4-r7}}",
    "ldr r2, ={any}",
    "bx r2",
    ".ltorg",
    ".size __aeabi_fdiv, . - __aeabi_fdiv",
    ".purgem digit",
    base = const BASE,
    any = sym divide_any_floats,
    dividend = const SIO.div_udividend().address() - BASE,
    divisor = const SIO.div_udividend().address() - BASE + 4,
    remainder = const SIO.div_remainder().address() - BASE,
    quotient = const SIO.div_quotient().address() - BASE,
);

/// As `__aeabi_uidivmod`.
#[code(division)]
#[unsafe(no_mangle)]
extern "C" fn __aeabi_idivmod(n: i32, d: i32) -> u64 {
    let (quotient, remainder) = divide_signed(n, d);
    join(remainder as u32, quotient as u32)
}

// They return the quotient in R0 and R1, and the remainder in R2 and R3, which
// no function in Rust can.
macro_rules! divmod_64 {
    ($name:literal, $divide:path) => {
        global_asm!(
            concat!(".section .code.division.", $name, ", \"ax\""),
            concat!(".global ", $name),
            concat!(".type ", $name, ", %function"),
            ".thumb_func",
            concat!($name, ":"),
            "push {{r4, lr}}",
            "sub sp, #16",
            "add r4, sp, #8",
            "str r4, [sp]",
            "bl {divide}",
            "ldr r2, [sp, #8]",
            "ldr r3, [sp, #12]",
            "add sp, #16",
            "pop {{r4, pc}}",
            concat!(".size ", $name, ", . - ", $name),
            divide = sym $divide,
        );
    };
}

divmod_64!("__aeabi_uldivmod", divide_64);
divmod_64!("__aeabi_ldivmod", divide_signed_64);

#[code(division)]
extern "C" fn divide_signed_64(n: i64, d: i64, remainder: &mut i64) -> i64 {
    let mut rest = 0;
    let quotient = divide_64(n.unsigned_abs(), d.unsigned_abs(), &mut rest) as i64;
    let rest = rest as i64;
    *remainder = if n < 0 { rest.wrapping_neg() } else { rest };
    if (n < 0) != (d < 0) { quotient.wrapping_neg() } else { quotient }
}

// 64-bit shifts by a variable and multiplications are calls to functions in
// flash, so these only use 32-bit ones.
#[code(division)]
extern "C" fn divide_64(n: u64, d: u64, remainder: &mut u64) -> u64 {
    let (n_high, n_low) = split(n);
    let (d_high, d_low) = split(d);
    if d_high == 0 {
        if n_high == 0 {
            let (quotient, rest) = divide(n_low, d_low);
            *remainder = rest as u64;
            return quotient as u64;
        }
        let (high, rest) = if n_high < d_low { (0, n_high) } else { divide(n_high, d_low) };
        let (low, rest) = divide_long(rest, n_low, d_low);
        *remainder = rest as u64;
        return join(high, low);
    }
    if n < d {
        *remainder = n;
        return 0;
    }
    // With only the highest 32 bits of `d`, the quotient is right or 1 too large
    // (Hacker's Delight, 9-5), so one less is right or 1 too small.
    let shift = d_high.leading_zeros();
    let (estimate, _) = divide_long(n_high >> 1, n_high << 31 | n_low >> 1, shift_left(d_high, d_low, shift));
    let mut quotient = (estimate >> (31 - shift)).saturating_sub(1);
    let (high, low) = multiply(quotient, d_low);
    let mut rest = n.wrapping_sub(join(high.wrapping_add(quotient.wrapping_mul(d_high)), low));
    if rest >= d {
        quotient = quotient.wrapping_add(1);
        rest = rest.wrapping_sub(d);
    }
    *remainder = rest;
    quotient as u64
}

/// Divides 64 bits, the high ones of which are less than `d`, 16 bits of the
/// quotient at a time.
#[code(division)]
fn divide_long(n_high: u32, n_low: u32, d: u32) -> (u32, u32) {
    if d >> 16 == 0 {
        let (high, rest) = divide(n_high << 16 | n_low >> 16, d);
        let (low, rest) = divide(rest << 16 | n_low & 0xffff, d);
        return (high << 16 | low, rest);
    }
    let shift = d.leading_zeros();
    let d = d << shift;
    let n_high = shift_left(n_high, n_low, shift);
    let n_low = n_low << shift;
    let (high, rest) = digit(n_high, n_low >> 16, d);
    let (low, rest) = digit(rest, n_low & 0xffff, d);
    (high << 16 | low, rest >> shift)
}

/// Divides `n << 16 | next` by `d`, whose highest bit is set, with `n < d`
/// (Knuth's algorithm D).
#[inline(always)]
fn digit(n: u32, next: u32, d: u32) -> (u32, u32) {
    let (d_high, d_low) = (d >> 16, d & 0xffff);
    let (mut quotient, rest) = divide(n, d_high);
    let product = quotient.wrapping_mul(d_low);
    let mut rest = rest << 16 | next;
    // The quotient without `d_low` is at most 2 too large.
    if rest < product {
        quotient = quotient.wrapping_sub(1);
        rest = rest.wrapping_add(d);
        // Otherwise it overflowed, and is enough.
        if rest >= d && rest < product {
            quotient = quotient.wrapping_sub(1);
            rest = rest.wrapping_add(d);
        }
    }
    (quotient, rest.wrapping_sub(product))
}

/// The high 32 bits of 64 shifted by less than 32.
#[inline(always)]
fn shift_left(high: u32, low: u32, shift: u32) -> u32 {
    high << shift | low >> 1 >> (31 - shift)
}

/// The high and the low 32 bits of the product.
#[inline(always)]
fn multiply(a: u32, b: u32) -> (u32, u32) {
    let (a_high, a_low) = (a >> 16, a & 0xffff);
    let (b_high, b_low) = (b >> 16, b & 0xffff);
    let low = a_low.wrapping_mul(b_low);
    let middle = a_high.wrapping_mul(b_low).wrapping_add(low >> 16);
    let other = a_low.wrapping_mul(b_high).wrapping_add(middle & 0xffff);
    // In assembly, or the compiler would make a call to `__aeabi_lmul` of it all.
    let mut high = a_high;
    unsafe {
        asm!("muls {a}, {b}", a = inout(reg) high, b = in(reg) b_high, options(pure, nomem, nostack));
    }
    let high = high.wrapping_add(middle >> 16).wrapping_add(other >> 16);
    (high, a.wrapping_mul(b))
}

#[inline(always)]
fn split(x: u64) -> (u32, u32) {
    ((x >> 32) as u32, x as u32)
}

#[inline(always)]
fn join(high: u32, low: u32) -> u64 {
    (high as u64) << 32 | low as u64
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the compiler calls for the arithmetic of `f32` without the F extension,
 * faster than compiler_builtins. Numbers below 2^-126, infinities and NaNs are
 * left to `devkit::math::arithmetic`. Weak, as a SoC can have faster ones.
 */

use core::arch::global_asm;

use devkit::code;
use devkit::math::arithmetic;

extern "C" fn add_any(a: u32, b: u32) -> u32 {
    arithmetic::add(a, b)
}

extern "C" fn mul_any(a: u32, b: u32) -> u32 {
    arithmetic::mul(a, b)
}

extern "C" fn div_any(a: u32, b: u32) -> u32 {
    arithmetic::div(a, b, |n, d| (n / d, n % d))
}

extern "C" fn to_i32_any(a: u32) -> i32 {
    arithmetic::to_i32(a)
}

extern "C" fn to_u32_any(a: u32) -> u32 {
    arithmetic::to_u32(a)
}

global_asm!(
    ".section .code.float.__addsf3, \"ax\"",
    ".weak __subsf3",
    ".weak __addsf3",
    ".type __subsf3, @function",
    ".type __addsf3, @function",
    "__subsf3:",
    "lui t0, 0x80000",
    "xor a1, a1, t0",
    "__addsf3:",
    // The larger one in a0.
    "slli a2, a0, 1",
    "slli a3, a1, 1",
    "bgeu a2, a3, 1f",
    "mv t0, a0",
    "mv a0, a1",
    "mv a1, t0",
    "mv t0, a2",
    "mv a2, a3",
    "mv a3, t0",
    "1:",
    "srli a2, a2, 24",
    "srli a3, a3, 24",
    "beqz a3, 9f",
    "li t0, 255",
    "beq a2, t0, 9f",
    "srli a4, a0, 31",
    "slli a4, a4, 31",
    "xor a5, a0, a1",
    // The fractions, with the point after bit 29.
    "lui t1, 0x20000",
    "slli a0, a0, 9",
    "srli a0, a0, 3",
    "or a0, a0, t1",
    "slli a1, a1, 9",
    "srli a1, a1, 3",
    "or a1, a1, t1",
    // What is shifted out of the smaller one is kept as its lowest bit.
    "sub a3, a2, a3",
    "beqz a3, 2f",
    "li t0, 30",
    "bgtu a3, t0, 8f",
    "srl t0, a1, a3",
    "sll t2, t0, a3",
    "sub t2, a1, t2",
    "snez t2, t2",
    "or a1, t0, t2",
    "2:",
    "bltz a5, 4f",
    "add a0, a0, a1",
    "srli t0, a0, 30",
    "beqz t0, 3f",
    "li t0, 254",
    "beq a2, t0, 7f",
    "andi t0, a0, 1",
    "srli a0, a0, 1",
    "or a0, a0, t0",
    "addi a2, a2, 1",
    // Rounds up if what is below, plus 1 for an odd number, is above a half. The
    // top bit of the fraction adds 1 to the exponent.
    "3:",
    "addi a2, a2, -1",
    "slli a2, a2, 23",
    "andi t0, a0, 63",
    "srli a0, a0, 6",
    "add a0, a0, a2",
    "andi t1, a0, 1",
    "add t0, t0, t1",
    "sltiu t0, t0, 33",
    "xori t0, t0, 1",
    "add a0, a0, t0",
    "or a0, a0, a4",
    "ret",
    "4:",
    "sub a0, a0, a1",
    "beqz a0, 10f",
    "srli t0, a0, 29",
    "bnez t0, 3b",
    "5:",
    "srli t0, a0, 22",
    "bnez t0, 6f",
    "slli a0, a0, 7",
    "addi a2, a2, -7",
    "j 5b",
    "6:",
    "slli a0, a0, 1",
    "addi a2, a2, -1",
    "srli t0, a0, 29",
    "beqz t0, 6b",
    "bgtz a2, 3b",
    // Below 2^-126, where nothing is left to round.
    "li t0, 1",
    "sub t0, t0, a2",
    "srl a0, a0, t0",
    "li a2, 1",
    "j 3b",
    "7:",
    "lui a0, 0x7f800",
    "or a0, a0, a4",
    "ret",
    "8:",
    "li a1, 1",
    "j 2b",
    "9:",
    "tail {any}",
    "10:",
    "ret",
    ".size __addsf3, . - __addsf3",
    any = sym add_any,
);

global_asm!(
    ".section .code.float.__mulsf3, \"ax\"",
    ".weak __mulsf3",
    ".type __mulsf3, @function",
    "__mulsf3:",
    "slli a2, a0, 1",
    "srli a2, a2, 24",
    "slli a3, a1, 1",
    "srli a3, a3, 24",
    "li t1, 254",
    "addi t0, a2, -1",
    "bgeu t0, t1, 6f",
    "addi t0, a3, -1",
    "bgeu t0, t1, 6f",
    "xor a4, a0, a1",
    "srli a4, a4, 31",
    "slli a4, a4, 31",
    "add a2, a2, a3",
    // The fractions, and then the product with the point after bit 31.
    "lui t0, 0x80000",
    "slli a0, a0, 8",
    "or a0, a0, t0",
    "slli a1, a1, 8",
    "or a1, a1, t0",
    "mulhu a3, a0, a1",
    "mul a0, a0, a1",
    "snez a0, a0",
    "or a0, a0, a3",
    "bltz a0, 1f",
    "slli a0, a0, 1",
    "addi a2, a2, -1",
    "1:",
    "addi a2, a2, -127",
    "bgeu a2, t1, 3f",
    // As in `__addsf3`.
    "2:",
    "slli a2, a2, 23",
    "andi t0, a0, 255",
    "srli a0, a0, 8",
    "add a0, a0, a2",
    "andi t1, a0, 1",
    "add t0, t0, t1",
    "sltiu t0, t0, 129",
    "xori t0, t0, 1",
    "add a0, a0, t0",
    "or a0, a0, a4",
    "ret",
    "3:",
    "bgtz a2, 5f",
    // Below 2^-126.
    "neg a2, a2",
    "li t0, 31",
    "bgtu a2, t0, 4f",
    "srl t0, a0, a2",
    "sll t1, t0, a2",
    "sub t1, a0, t1",
    "snez t1, t1",
    "or a0, t0, t1",
    "li a2, 0",
    "j 2b",
    "4:",
    "mv a0, a4",
    "ret",
    "5:",
    "lui a0, 0x7f800",
    "or a0, a0, a4",
    "ret",
    "6:",
    "tail {any}",
    ".size __mulsf3, . - __mulsf3",
    any = sym mul_any,
);

global_asm!(
    ".section .code.float.__divsf3, \"ax\"",
    ".weak __divsf3",
    ".type __divsf3, @function",
    "__divsf3:",
    "slli a2, a0, 1",
    "srli a2, a2, 24",
    "slli a3, a1, 1",
    "srli a3, a3, 24",
    "li t1, 254",
    "addi t0, a2, -1",
    "bgeu t0, t1, 1f",
    "addi t0, a3, -1",
    "bgeu t0, t1, 1f",
    "sub a2, a2, a3",
    "lui t0, 0x80000",
    "xor a4, a0, a1",
    "and a4, a4, t0",
    // The fractions, with the point after bit 31.
    "slli a3, a0, 8",
    "or a3, a3, t0",
    "slli a5, a1, 8",
    "or a5, a5, t0",
    // The reciprocal in Q32, first from the upper half of the divisor, then with
    // an iteration of Newton's method. It is up to 2 too high or 5 too low.
    "srli t1, a5, 16",
    "li t2, -1",
    "divu t2, t2, t1",
    "slli t2, t2, 15",
    "mulhu t1, t2, a5",
    "sub t1, t0, t1",
    "slli t1, t1, 2",
    "srli t3, t2, 1",
    "mulh t1, t3, t1",
    "add t2, t2, t1",
    // The quotient, and whether it is 1 or more. 62 instead of a half of 64 makes
    // up for what is too high, so the rounded one is right or 1 too low.
    "mulhu t1, a3, t2",
    "srli t2, t1, 31",
    "addi t1, t1, 62",
    "addi t3, t2, 7",
    "srl t1, t1, t3",
    // Twice what is left of the dividend, which is above the divisor then. A
    // quotient is never in the middle of two numbers.
    "xori t3, t2, 17",
    "sll a3, a3, t3",
    "srli a5, a5, 7",
    "mul t4, t1, a5",
    "sub a3, a3, t4",
    "srli a5, a5, 1",
    "slt a3, a5, a3",
    "add t1, t1, a3",
    // The top bit of the fraction adds 1 to the exponent.
    "add a2, a2, t2",
    "addi a2, a2, 125",
    "li t3, 254",
    "bgeu a2, t3, 1f",
    "slli a2, a2, 23",
    "add a0, a2, t1",
    "or a0, a0, a4",
    "ret",
    "1:",
    "tail {any}",
    ".size __divsf3, . - __divsf3",
    any = sym div_any,
);

/// `$less` sets a0 for numbers that are in the order of their bits, `$greater` for
/// those in the reverse one, and `$nan` is a0 for NaN.
macro_rules! compare {
    ($name:literal, $less:literal, $greater:literal, $nan:literal) => {
        global_asm!(
            concat!(".section .code.float.", $name, ", \"ax\""),
            concat!(".weak ", $name),
            concat!(".type ", $name, ", @function"),
            concat!($name, ":"),
            "or a2, a0, a1",
            "lui a3, 0x7f800",
            "bltz a2, 1f",
            "bltu a3, a0, 3f",
            "bltu a3, a1, 3f",
            $less,
            "ret",
            "1:",
            "slli a4, a0, 1",
            "slli a5, a1, 1",
            "slli a3, a3, 1",
            "bltu a3, a4, 3f",
            "bltu a3, a5, 3f",
            "or a4, a4, a5",
            "beqz a4, 4f",
            "and a2, a0, a1",
            "bltz a2, 2f",
            $less,
            "ret",
            "2:",
            $greater,
            "ret",
            "3:",
            concat!("li a0, ", $nan),
            "ret",
            "4:",
            "li a0, 0",
            "ret",
            concat!(".size ", $name, ", . - ", $name),
        );
    };
}

compare!("__ltsf2", "slt a0, a0, a1\nneg a0, a0", "slt a0, a1, a0\nneg a0, a0", 0);
compare!("__gesf2", "slt a0, a0, a1\nneg a0, a0", "slt a0, a1, a0\nneg a0, a0", -1);
compare!("__gtsf2", "slt a0, a1, a0", "slt a0, a0, a1", 0);
compare!("__lesf2", "slt a0, a1, a0", "slt a0, a0, a1", 1);

global_asm!(
    ".section .code.float.__eqsf2, \"ax\"",
    ".weak __eqsf2",
    ".weak __nesf2",
    ".type __eqsf2, @function",
    ".type __nesf2, @function",
    "__eqsf2:",
    "__nesf2:",
    "beq a0, a1, 1f",
    // 0 and -0 are equal.
    "or a0, a0, a1",
    "slli a0, a0, 1",
    "ret",
    "1:",
    "slli a0, a0, 1",
    "lui a1, 0xff000",
    "sltu a0, a1, a0",
    "ret",
    ".size __eqsf2, . - __eqsf2",
);

global_asm!(
    ".section .code.float.__unordsf2, \"ax\"",
    ".weak __unordsf2",
    ".type __unordsf2, @function",
    "__unordsf2:",
    "slli a0, a0, 1",
    "slli a1, a1, 1",
    "lui a2, 0xff000",
    "sltu a0, a2, a0",
    "sltu a1, a2, a1",
    "or a0, a0, a1",
    "ret",
    ".size __unordsf2, . - __unordsf2",
);

// Only the lowest 5 bits of a shift count.
global_asm!(
    ".section .code.float.__fixsfsi, \"ax\"",
    ".weak __fixsfsi",
    ".type __fixsfsi, @function",
    "__fixsfsi:",
    "slli a1, a0, 1",
    "srli a1, a1, 24",
    "li a2, 158",
    "sub a2, a2, a1",
    "blez a2, 2f",
    "li a3, 31",
    "bltu a3, a2, 1f",
    "slli a3, a0, 8",
    "lui a4, 0x80000",
    "or a3, a3, a4",
    "srl a3, a3, a2",
    "srai a4, a0, 31",
    "xor a0, a3, a4",
    "sub a0, a0, a4",
    "ret",
    "1:",
    "li a0, 0",
    "ret",
    "2:",
    "tail {any}",
    ".size __fixsfsi, . - __fixsfsi",
    any = sym to_i32_any,
);

global_asm!(
    ".section .code.float.__fixunssfsi, \"ax\"",
    ".weak __fixunssfsi",
    ".type __fixunssfsi, @function",
    "__fixunssfsi:",
    "srli a1, a0, 23",
    "li a2, 158",
    "sub a2, a2, a1",
    "bltz a2, 2f",
    "li a3, 31",
    "bltu a3, a2, 1f",
    "slli a0, a0, 8",
    "lui a4, 0x80000",
    "or a0, a0, a4",
    "srl a0, a0, a2",
    "ret",
    "1:",
    "li a0, 0",
    "ret",
    "2:",
    "tail {any}",
    ".size __fixunssfsi, . - __fixunssfsi",
    any = sym to_u32_any,
);

global_asm!(
    ".section .code.float.__floatsisf, \"ax\"",
    ".weak __floatsisf",
    ".weak __floatunsisf",
    ".type __floatsisf, @function",
    ".type __floatunsisf, @function",
    "__floatsisf:",
    "srai a5, a0, 31",
    "xor a0, a0, a5",
    "sub a0, a0, a5",
    "slli a4, a5, 31",
    "j 1f",
    "__floatunsisf:",
    "li a4, 0",
    "1:",
    "beqz a0, 7f",
    "srli a3, a0, 24",
    "bnez a3, 8f",
    // Numbers below 2^24 are exact, with the top bit at bit 23.
    "li a2, 149",
    "srli a3, a0, 8",
    "bnez a3, 2f",
    "slli a0, a0, 16",
    "addi a2, a2, -16",
    "2:",
    "srli a3, a0, 16",
    "bnez a3, 3f",
    "slli a0, a0, 8",
    "addi a2, a2, -8",
    "3:",
    "srli a3, a0, 20",
    "bnez a3, 4f",
    "slli a0, a0, 4",
    "addi a2, a2, -4",
    "4:",
    "srli a3, a0, 22",
    "bnez a3, 5f",
    "slli a0, a0, 2",
    "addi a2, a2, -2",
    "5:",
    "srli a3, a0, 23",
    "bnez a3, 6f",
    "slli a0, a0, 1",
    "addi a2, a2, -1",
    "6:",
    "slli a2, a2, 23",
    "add a0, a0, a2",
    "or a0, a0, a4",
    "7:",
    "ret",
    // The others have it at bit 31.
    "8:",
    "li a2, 157",
    "srli a3, a0, 28",
    "bnez a3, 9f",
    "slli a0, a0, 4",
    "addi a2, a2, -4",
    "9:",
    "srli a3, a0, 30",
    "bnez a3, 10f",
    "slli a0, a0, 2",
    "addi a2, a2, -2",
    "10:",
    "bltz a0, 11f",
    "slli a0, a0, 1",
    "addi a2, a2, -1",
    // As in `__addsf3`.
    "11:",
    "slli a2, a2, 23",
    "andi a3, a0, 255",
    "srli a0, a0, 8",
    "add a0, a0, a2",
    "andi a5, a0, 1",
    "add a3, a3, a5",
    "sltiu a3, a3, 129",
    "xori a3, a3, 1",
    "add a0, a0, a3",
    "or a0, a0, a4",
    "ret",
    ".size __floatsisf, . - __floatsisf",
);

#[code(float)]
#[linkage = "weak"]
#[unsafe(no_mangle)]
extern "C" fn __floatdisf(n: i64) -> u32 {
    arithmetic::from_i64(n)
}

#[code(float)]
#[linkage = "weak"]
#[unsafe(no_mangle)]
extern "C" fn __floatundisf(n: u64) -> u32 {
    arithmetic::from_u64(n)
}

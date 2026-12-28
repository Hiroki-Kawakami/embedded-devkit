/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * RISC-V in machine mode: reset. Reset initializes RAM and calls
 * `__devkit_start`, which the application defines with `devkit::entry!`.
 */

#![no_std]
#![cfg_attr(not(target_feature = "f"), feature(linkage))]

#[cfg(not(target_feature = "f"))]
mod float;
pub mod interrupt;
pub mod thread;

// In assembly: Rust code may touch .bss/.data before they are initialized.
core::arch::global_asm!(
    ".section .text.Reset, \"ax\"",
    ".global Reset",
    ".type Reset, @function",
    "Reset:",
    "csrci mstatus, 8",
    "csrw mie, zero",
    ".if {fpu}",
    "li t0, {fs_initial}",
    "csrs mstatus, t0",
    ".endif",
    "la sp, _stack_start",
    "la t0, __sbss",
    "la t1, __ebss",
    "1:",
    "bgeu t0, t1, 2f",
    "sw zero, 0(t0)",
    "addi t0, t0, 4",
    "j 1b",
    "2:",
    "la t3, __copy_table",
    "la t4, __ecopy_table",
    "3:",
    "bgeu t3, t4, 6f",
    "lw t0, 0(t3)",
    "lw t1, 4(t3)",
    "lw t2, 8(t3)",
    "addi t3, t3, 12",
    "4:",
    "bgeu t0, t1, 3b",
    "lw t5, 0(t2)",
    "sw t5, 0(t0)",
    "addi t0, t0, 4",
    "addi t2, t2, 4",
    "j 4b",
    "6:",
    // What traps keep for the first hart, as `thread::init` sets it.
    "la t0, __devkit_harts",
    "la t1, _interrupt_stack_start",
    "sw t1, 0(t0)",
    "csrw mscratch, t0",
    "call __devkit_start",
    "unimp",
    ".size Reset, . - Reset",
    fpu = const thread::HAS_FPU as usize,
    fs_initial = const thread::FS_INITIAL,
);

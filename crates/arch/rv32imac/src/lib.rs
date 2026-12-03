/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * RV32IMAC in machine mode: reset. Reset initializes RAM and calls
 * `__devkit_start`, which the application defines with `devkit::entry!`.
 */

#![no_std]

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
    "la sp, _stack_start",
    // What `thread` keeps there while no trap is handled.
    "la t0, _interrupt_stack_start",
    "csrw mscratch, t0",
    "la t0, __sbss",
    "la t1, __ebss",
    "1:",
    "bgeu t0, t1, 2f",
    "sw zero, 0(t0)",
    "addi t0, t0, 4",
    "j 1b",
    "2:",
    "la t0, __sdata",
    "la t1, __edata",
    "la t2, __sidata",
    "3:",
    "bgeu t0, t1, 4f",
    "lw t3, 0(t2)",
    "sw t3, 0(t0)",
    "addi t0, t0, 4",
    "addi t2, t2, 4",
    "j 3b",
    "4:",
    "la t0, __sram_code",
    "la t1, __eram_code",
    "la t2, __siram_code",
    "5:",
    "bgeu t0, t1, 6f",
    "lw t3, 0(t2)",
    "sw t3, 0(t0)",
    "addi t0, t0, 4",
    "addi t2, t2, 4",
    "j 5b",
    "6:",
    "call __devkit_start",
    "unimp",
    ".size Reset, . - Reset",
);

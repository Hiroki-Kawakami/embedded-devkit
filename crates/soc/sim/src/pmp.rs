/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The guard of the stack of the calling core: entry 0 of the PMP. Only locked
 * entries apply to machine mode, and Smepmp lets them change.
 */

use core::arch::asm;

use devkit::code;
use devkit::platform::STACK_GUARD;

const MSECCFG: usize = 0x747;
/// `mseccfg.RLB`.
const RULE_LOCKING_BYPASS: usize = 1 << 2;
/// Entry 0 is locked, matches a naturally aligned power of two, and allows
/// nothing. The others are off.
const GUARD: usize = 1 << 7 | 3 << 3;
/// The trailing ones of the address of an entry of `STACK_GUARD` bytes.
const NAPOT_GUARD: usize = (STACK_GUARD >> 3) - 1;
const _: () = assert!(STACK_GUARD.is_power_of_two() && STACK_GUARD >= 8);

/// Once on each core, before its stack is guarded.
pub(crate) fn init_core() {
    unsafe {
        asm!(
            "csrw {mseccfg}, {bypass}",
            mseccfg = const MSECCFG,
            bypass = in(reg) RULE_LOCKING_BYPASS,
            options(nostack, preserves_flags),
        )
    };
}

#[code(kernel)]
#[unsafe(no_mangle)]
fn __devkit_stack_limit(limit: usize) {
    let address = (limit - STACK_GUARD) >> 2 | NAPOT_GUARD;
    unsafe {
        asm!(
            "csrw pmpaddr0, {address}",
            "csrw pmpcfg0, {guard}",
            address = in(reg) address,
            guard = in(reg) GUARD,
            options(nostack, preserves_flags),
        )
    };
}

// For the arch's traps, while they move the stack pointer: they may only change
// t0 and t2, return to t1, and `_on` takes the limit in t2.
core::arch::global_asm!(
    ".section .code.kernel.__devkit_stack_monitor, \"ax\"",
    ".global __devkit_stack_monitor_off",
    "__devkit_stack_monitor_off:",
    "csrw pmpcfg0, zero",
    "jr t1",
    ".global __devkit_stack_monitor_on",
    "__devkit_stack_monitor_on:",
    "addi t2, t2, -{size}",
    "srli t2, t2, 2",
    "ori t2, t2, {napot}",
    "csrw pmpaddr0, t2",
    "li t2, {guard}",
    "csrw pmpcfg0, t2",
    "jr t1",
    size = const STACK_GUARD,
    napot = const NAPOT_GUARD,
    guard = const GUARD,
);

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The guard of the stack of the calling Hazard3: PMP region 0, which Xh3pmpm
 * applies to machine mode without locking it (RP2350 datasheet, chapter 3.8.3).
 */

use core::arch::asm;

use devkit_core::code;
use devkit_core::platform::STACK_GUARD;

/// Region 0 matches a naturally aligned power of two, and allows nothing.
const PMPCFG0_NAPOT: usize = 3 << 3;
const PMPCFG0_REGION0: usize = 0xff;
/// The trailing ones of the address of a region of `STACK_GUARD` bytes.
const NAPOT_GUARD: usize = (STACK_GUARD >> 3) - 1;
const _: () = assert!(STACK_GUARD.is_power_of_two() && STACK_GUARD >= 32);

/// Once on each core, before its stack is guarded.
pub(crate) fn init_core() {
    unsafe {
        asm!(
            "csrci 0xbd0, 1",
            "csrc pmpcfg0, {mask}",
            "csrs pmpcfg0, {napot}",
            mask = in(reg) PMPCFG0_REGION0,
            napot = in(reg) PMPCFG0_NAPOT,
            options(nostack, preserves_flags),
        )
    };
}

#[code(kernel)]
#[unsafe(no_mangle)]
fn __devkit_stack_limit(limit: usize) {
    let address = (limit - STACK_GUARD) >> 2 | NAPOT_GUARD;
    unsafe { asm!("csrw pmpaddr0, {}", "csrsi 0xbd0, 1", in(reg) address, options(nostack, preserves_flags)) };
}

// For the arch's traps, while they move the stack pointer: they may only change
// t0 and t2, return to t1, and `_on` takes the limit in t2.
core::arch::global_asm!(
    ".section .code.kernel.__devkit_stack_monitor, \"ax\"",
    ".global __devkit_stack_monitor_off",
    "__devkit_stack_monitor_off:",
    "csrci 0xbd0, 1",
    "jr t1",
    ".global __devkit_stack_monitor_on",
    "__devkit_stack_monitor_on:",
    "addi t2, t2, -{guard}",
    "srli t2, t2, 2",
    "ori t2, t2, {napot}",
    "csrw pmpaddr0, t2",
    "csrsi 0xbd0, 1",
    "jr t1",
    guard = const STACK_GUARD,
    napot = const NAPOT_GUARD,
);

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * ARMv8-M Mainline with the FPU, in the Secure state: vector table, reset and
 * the start of other cores. Reset initializes RAM and calls `__devkit_start`,
 * which the application defines with `devkit::entry!`.
 */

#![no_std]

pub mod interrupt;
pub mod thread;

use devkit_core::code;

unsafe extern "C" {
    fn Reset() -> !;
}

unsafe extern "Rust" {
    /// Defined by the soc crate: handles an interrupt.
    fn __devkit_interrupt(irq: usize);
}

#[unsafe(link_section = ".vector_table.reset")]
#[unsafe(no_mangle)]
#[used]
static __RESET_VECTOR: unsafe extern "C" fn() -> ! = Reset;

#[unsafe(link_section = ".vector_table.exceptions")]
#[unsafe(no_mangle)]
#[used]
static __EXCEPTIONS: [Option<unsafe extern "C" fn()>; 14] = [
    Some(default_handler), // NMI
    Some(thread::HardFault),
    Some(thread::HardFault), // MemManage
    Some(thread::HardFault), // BusFault
    Some(thread::HardFault), // UsageFault
    Some(thread::HardFault), // SecureFault
    None,
    None,
    None,
    Some(default_handler), // SVCall
    Some(default_handler), // DebugMonitor
    None,
    Some(thread::PendSV),
    Some(default_handler), // SysTick
];

/// The vectors of the SoC's `count` interrupts, which all pass their number on
/// to `__devkit_interrupt`.
#[macro_export]
macro_rules! interrupts {
    ($count:expr) => {
        #[unsafe(link_section = ".vector_table.interrupts")]
        #[unsafe(no_mangle)]
        #[used]
        static __INTERRUPTS: [unsafe extern "C" fn(); $count] = [$crate::interrupt_handler; $count];
    };
}

unsafe extern "C" fn default_handler() {
    loop {}
}

#[doc(hidden)]
#[code(kernel)]
pub unsafe extern "C" fn interrupt_handler() {
    if let Some(irq) = interrupt::current() {
        unsafe { __devkit_interrupt(irq) };
    }
}

// In assembly: Rust code may touch .bss/.data before they are initialized, and
// use the FPU before it is enabled. A debugger or a boot stage may have left
// VTOR at a ROM table, and MSPLIM above the new stack.
core::arch::global_asm!(
    ".section .text.Reset, \"ax\"",
    ".global Reset",
    ".type Reset, %function",
    ".thumb_func",
    "Reset:",
    "movs r0, #0",
    "msr MSPLIM, r0",
    "ldr r0, =_stack_start",
    "mov sp, r0",
    "ldr r0, =0xE000ED08",
    "ldr r1, =__vector_table",
    "str r1, [r0]",
    // CPACR: full access to CP10 and CP11, the FPU.
    "ldr r0, =0xE000ED88",
    "ldr r1, [r0]",
    "orr r1, r1, #0xf00000",
    "str r1, [r0]",
    "dsb",
    "isb",
    "ldr r0, =__sbss",
    "ldr r1, =__ebss",
    "movs r2, #0",
    "1:",
    "cmp r0, r1",
    "bhs 2f",
    "str r2, [r0], #4",
    "b 1b",
    "2:",
    "ldr r0, =__sdata",
    "ldr r1, =__edata",
    "ldr r2, =__sidata",
    "3:",
    "cmp r0, r1",
    "bhs 4f",
    "ldr r3, [r2], #4",
    "str r3, [r0], #4",
    "b 3b",
    "4:",
    "ldr r0, =__sram_code",
    "ldr r1, =__eram_code",
    "ldr r2, =__siram_code",
    "5:",
    "cmp r0, r1",
    "bhs 6f",
    "ldr r3, [r2], #4",
    "str r3, [r0], #4",
    "b 5b",
    "6:",
    "bl __devkit_start",
    "udf #0",
    ".ltorg",
    ".size Reset, . - Reset",
    ".section .text.StartCore, \"ax\"",
    ".global StartCore",
    ".type StartCore, %function",
    ".thumb_func",
    "StartCore:",
    "ldr r0, =0xE000ED88",
    "ldr r1, [r0]",
    "orr r1, r1, #0xf00000",
    "str r1, [r0]",
    "dsb",
    "isb",
    "bl __devkit_start_secondary",
    "udf #0",
    ".ltorg",
    ".size StartCore, . - StartCore",
);

/// Where a core other than the first starts, with its stack and vector table
/// set: it enables its FPU and calls `__devkit_start_secondary`, which the SoC
/// defines as `extern "C" fn() -> !`.
pub fn start_core_entry() -> usize {
    unsafe extern "C" {
        fn StartCore();
    }
    StartCore as unsafe extern "C" fn() as usize
}

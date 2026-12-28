/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * ARMv6-M: vector table and reset. Reset initializes RAM and calls
 * `__devkit_start`, which the application defines with `devkit::entry!`.
 */

#![no_std]

mod atomic;
mod builtins;
mod float;
pub mod interrupt;
pub mod thread;

use devkit::code;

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
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    Some(default_handler), // SVCall
    None,
    None,
    Some(thread::PendSV),
    Some(default_handler), // SysTick
];

#[unsafe(link_section = ".vector_table.interrupts")]
#[unsafe(no_mangle)]
#[used]
static __INTERRUPTS: [unsafe extern "C" fn(); interrupt::COUNT] = [interrupt_handler; interrupt::COUNT];

unsafe extern "C" fn default_handler() {
    loop {}
}

#[code(kernel)]
unsafe extern "C" fn interrupt_handler() {
    if let Some(irq) = interrupt::current() {
        unsafe { __devkit_interrupt(irq) };
    }
}

// In assembly: Rust code may touch .bss/.data before they are initialized.
// VTOR is set because a debugger or a boot stage may have started this image
// with VTOR still pointing at a ROM table.
core::arch::global_asm!(
    ".section .text.Reset, \"ax\"",
    ".global Reset",
    ".type Reset, %function",
    ".thumb_func",
    "Reset:",
    "ldr r0, =_stack_start",
    "mov sp, r0",
    "ldr r0, =0xE000ED08",
    "ldr r1, =__vector_table",
    "str r1, [r0]",
    "ldr r0, =__sbss",
    "ldr r1, =__ebss",
    "movs r2, #0",
    "1:",
    "cmp r0, r1",
    "bhs 2f",
    "stmia r0!, {{r2}}",
    "b 1b",
    "2:",
    "ldr r0, =__sdata",
    "ldr r1, =__edata",
    "ldr r2, =__sidata",
    "3:",
    "cmp r0, r1",
    "bhs 4f",
    "ldmia r2!, {{r3}}",
    "stmia r0!, {{r3}}",
    "b 3b",
    "4:",
    "ldr r0, =__sram_code",
    "ldr r1, =__eram_code",
    "ldr r2, =__siram_code",
    "5:",
    "cmp r0, r1",
    "bhs 6f",
    "ldmia r2!, {{r3}}",
    "stmia r0!, {{r3}}",
    "b 5b",
    "6:",
    "bl __devkit_start",
    "udf #0",
    ".ltorg",
    ".size Reset, . - Reset",
);

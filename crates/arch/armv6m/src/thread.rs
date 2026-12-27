/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Switching between threads, which use PSP, in PendSV. Everything that handles
 * interrupts uses MSP.
 */

use core::arch::{asm, global_asm};
use core::fmt;
use core::ptr::with_exposed_provenance_mut;

use devkit::platform::STACK_GUARD;
use devkit::reg::{RW, Reg, W};

const ICSR: Reg<u32, W> = unsafe { Reg::new(0xe000_ed04) };
const SHPR3: Reg<u32, RW> = unsafe { Reg::new(0xe000_ed20) };
const MPU_CTRL: Reg<u32, RW> = unsafe { Reg::new(0xe000_ed94) };
const MPU_RNR: Reg<u32, RW> = unsafe { Reg::new(0xe000_ed98) };
const MPU_RBAR: Reg<u32, RW> = unsafe { Reg::new(0xe000_ed9c) };
const MPU_RASR: Reg<u32, RW> = unsafe { Reg::new(0xe000_eda0) };

const PENDSVSET: u32 = 1 << 28;
const PENDSV_LOWEST: u32 = 0xff << 16;
/// The MPU does not apply to HardFault and NMI, and only adds to the default
/// memory map.
const MPU_ENABLE_PRIVDEFENA: u32 = 1 << 0 | 1 << 2;
const MPU_THREAD_STACK: u32 = 0;
const MPU_INTERRUPT_STACK: u32 = 1;
/// No access, 256 bytes, enabled.
const MPU_NO_ACCESS: u32 = 1 << 28 | 7 << 1 | 1;
const MPU_SUBREGION: usize = 256 / 8;

const THUMB: u32 = 1 << 24;
const FRAME: usize = 32;
/// What the hardware and PendSV save on a thread's stack.
pub const SWITCH_FRAME: usize = FRAME + 32;

const _: () = assert!(STACK_GUARD == MPU_SUBREGION);

/// What PendSV and HardFault call. Set by `init`, so that a program without
/// the kernel does not contain it. HardFault just stops if it is 0.
#[unsafe(no_mangle)]
static mut __devkit_switch: usize = 0;
#[unsafe(no_mangle)]
static mut __devkit_hard_fault: usize = 0;

/// Allows for switches on this core, and guards the start of the stack for its
/// interrupts.
///
/// # Safety
/// Called once on each core, with interrupts off.
pub unsafe fn init(interrupt_stack: usize) {
    unsafe {
        (&raw mut __devkit_switch).write_volatile(devkit::platform::switch as *const () as usize);
        (&raw mut __devkit_hard_fault).write_volatile(hard_fault as *const () as usize);
        guard(MPU_INTERRUPT_STACK, interrupt_stack);
    }
    SHPR3.modify(|w| *w |= PENDSV_LOWEST);
    MPU_CTRL.write_value(MPU_ENABLE_PRIVDEFENA);
    sync();
}

/// Uses another stack for interrupts, but leaves the caller on the one it has.
///
/// # Safety
/// Called once after `init`, with interrupts off.
#[inline(never)]
pub unsafe fn split_stack(interrupt_stack_end: usize) {
    unsafe {
        asm!(
            "mrs {sp}, MSP",
            "msr PSP, {sp}",
            "msr CONTROL, {use_psp}",
            "isb",
            "msr MSP, {interrupt_sp}",
            sp = out(reg) _,
            use_psp = in(reg) 2,
            interrupt_sp = in(reg) interrupt_stack_end,
            options(preserves_flags),
        );
    }
}

/// Leaves the stack in use to interrupts, from its end, turns them on and calls
/// `entry` with null on another one.
///
/// # Safety
/// Called once after `init`, with interrupts off, instead of `split_stack`.
pub unsafe fn leave_interrupt_stack(
    interrupt_stack_end: usize,
    stack_end: usize,
    entry: extern "C" fn(*mut ()) -> !,
) -> ! {
    unsafe {
        asm!(
            "msr PSP, r1",
            "msr CONTROL, r2",
            "isb",
            "msr MSP, r3",
            "cpsie i",
            "movs r0, #0",
            "bx r4",
            in("r1") stack_end,
            in("r2") 2,
            in("r3") interrupt_stack_end,
            in("r4") entry,
            options(noreturn),
        )
    }
}

/// See `Platform::guard_stack`.
///
/// # Safety
/// As for that.
pub unsafe fn guard_stack(start: usize) {
    unsafe { guard(MPU_THREAD_STACK, start) };
    sync();
}

unsafe fn guard(region: u32, start: usize) {
    let subregion = start / MPU_SUBREGION % 8;
    MPU_RNR.write_value(region);
    // Or the new address would be used with the old subregion.
    MPU_RASR.write_value(0);
    MPU_RBAR.write_value((start & !255) as u32);
    MPU_RASR.write_value(MPU_NO_ACCESS | (0xff & !(1 << subregion)) << 8);
}

fn guarded(region: u32) -> usize {
    MPU_RNR.write_value(region);
    let disabled = MPU_RASR.read() >> 8 & 0xff;
    (MPU_RBAR.read() & !255) as usize + disabled.trailing_ones() as usize * MPU_SUBREGION
}

fn sync() {
    unsafe { asm!("dsb", "isb", options(nostack, preserves_flags)) };
}

pub fn request_switch() {
    ICSR.write_value(PENDSVSET);
}

/// See `Platform::init_context`.
///
/// # Safety
/// As for that.
pub unsafe fn init_context(stack_end: usize, entry: extern "C" fn(*mut ()) -> !, arg: *mut ()) -> usize {
    // R4 to R11, which PendSV restores, then R0 to R3, R12, LR, PC and xPSR.
    let mut frame = [0; 16];
    frame[8] = arg.expose_provenance() as u32;
    // Without bit 0, which is in xPSR.
    frame[14] = entry as *const () as u32 & !1;
    frame[15] = THUMB;
    let sp = (stack_end & !7) - size_of_val(&frame);
    unsafe { with_exposed_provenance_mut::<[u32; 16]>(sp).write(frame) };
    sp
}

unsafe extern "C" {
    pub(crate) fn PendSV();
    pub(crate) fn HardFault();
}

global_asm!(
    ".section .code.kernel.PendSV, \"ax\"",
    ".global PendSV",
    ".type PendSV, %function",
    ".thumb_func",
    "PendSV:",
    "mrs r0, PSP",
    "subs r0, #32",
    "mov r1, r0",
    "stmia r1!, {{r4-r7}}",
    "mov r4, r8",
    "mov r5, r9",
    "mov r6, r10",
    "mov r7, r11",
    "stmia r1!, {{r4-r7}}",
    "push {{r3, lr}}", // Two, to keep the stack aligned.
    "ldr r1, =__devkit_switch",
    "ldr r1, [r1]",
    "blx r1",
    "mov r1, r0",
    "adds r1, #16",
    "ldmia r1!, {{r4-r7}}",
    "mov r8, r4",
    "mov r9, r5",
    "mov r10, r6",
    "mov r11, r7",
    "msr PSP, r1",
    "ldmia r0!, {{r4-r7}}",
    "pop {{r3, pc}}",
    ".ltorg",
    ".size PendSV, . - PendSV",
);

/// R4 to R11, which functions leave as they were for their callers.
#[repr(C)]
struct Saved([u32; 8]);

impl fmt::Display for Saved {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        let [r4, r5, r6, r7, r8, r9, r10, r11] = self.0;
        writeln!(out, "R4 {r4:08x} R5 {r5:08x} R6 {r6:08x} R7 {r7:08x}")?;
        writeln!(out, "R8 {r8:08x} R9 {r9:08x} R10 {r10:08x} R11 {r11:08x}")
    }
}

#[repr(C)]
struct Registers {
    saved: Saved,
    sp: u32,
    pc: u32,
}

/// See `Platform::with_registers`.
#[inline(never)]
pub fn with_registers(report: &mut dyn FnMut(usize, &dyn fmt::Display)) {
    let mut registers = Registers { saved: Saved([0; 8]), sp: 0, pc: 0 };
    unsafe { __devkit_registers(&mut registers) };
    let Registers { saved, sp, pc } = registers;
    report(sp as usize, &format_args!("PC {pc:08x} SP {sp:08x}\n{saved}"));
}

unsafe extern "C" {
    /// With the return address as the PC.
    fn __devkit_registers(registers: *mut Registers);
}

global_asm!(
    ".section .text.__devkit_registers, \"ax\"",
    ".global __devkit_registers",
    ".type __devkit_registers, %function",
    ".thumb_func",
    "__devkit_registers:",
    "stmia r0!, {{r4-r7}}",
    "mov r1, r8",
    "mov r2, r9",
    "mov r3, r10",
    "stmia r0!, {{r1-r3}}",
    "mov r1, r11",
    "mov r2, sp",
    "mov r3, lr",
    "stmia r0!, {{r1-r3}}",
    "bx lr",
    ".size __devkit_registers, . - __devkit_registers",
);

// In assembly, to get the registers of what faulted.
global_asm!(
    ".section .text.HardFault, \"ax\"",
    ".global HardFault",
    ".type HardFault, %function",
    ".thumb_func",
    "HardFault:",
    "ldr r3, =__devkit_hard_fault",
    "ldr r3, [r3]",
    "cmp r3, #0",
    "1:",
    "beq 1b",
    "mrs r0, MSP",
    "mov r1, lr",
    "movs r2, #4", // EXC_RETURN_SPSEL
    "tst r1, r2",
    "beq 2f",
    "mrs r0, PSP",
    "2:",
    "sub sp, #32",
    "mov r2, sp",
    "stmia r2!, {{r4-r7}}",
    "mov r4, r8",
    "mov r5, r9",
    "mov r6, r10",
    "mov r7, r11",
    "stmia r2!, {{r4-r7}}",
    "mov r2, sp",
    "bx r3",
    ".ltorg",
    ".size HardFault, . - HardFault",
);

/// `frame` is where R0 to R3, R12, LR, PC and xPSR were saved.
unsafe extern "C" fn hard_fault(frame: *const u32, exc_return: usize, saved: &Saved) -> ! {
    // Bit 3 is set if what faulted did not handle an interrupt.
    let in_handler = exc_return & 8 == 0;
    // The MPU also applies to saving the frame, which is skipped then.
    let guard = guarded(if in_handler { MPU_INTERRUPT_STACK } else { MPU_THREAD_STACK });
    if frame.addr() < guard + STACK_GUARD && frame.addr() + FRAME > guard {
        let sp = frame.addr() + FRAME;
        devkit::platform::fault(
            sp,
            in_handler,
            format_args!("HardFault: SP {sp:08x}, the other registers could not be saved\n{saved}"),
        );
    }
    let [r0, r1, r2, r3, r12, lr, pc, xpsr] = unsafe { frame.cast::<[u32; 8]>().read_volatile() };
    // Bit 9 is set if a word was skipped to align the frame.
    let sp = frame.addr() + FRAME + (xpsr >> 9 & 1) as usize * 4;
    devkit::platform::fault(
        sp,
        in_handler,
        format_args!(
            "HardFault: PC {pc:08x} LR {lr:08x} SP {sp:08x} xPSR {xpsr:08x}\n\
             R0 {r0:08x} R1 {r1:08x} R2 {r2:08x} R3 {r3:08x} R12 {r12:08x}\n{saved}"
        ),
    )
}

pub fn idle() {
    unsafe { asm!("dsb", "wfi", options(nostack, preserves_flags)) };
}

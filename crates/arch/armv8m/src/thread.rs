/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Switching between threads, which use PSP, in PendSV. Everything that handles
 * interrupts uses MSP. PSPLIM and MSPLIM guard the stacks.
 */

use core::arch::{asm, global_asm};
use core::fmt;
use core::ptr::with_exposed_provenance_mut;

use devkit::platform::STACK_GUARD;
use devkit::reg::{RW, Reg, W};

const ICSR: Reg<u32, W> = unsafe { Reg::new(0xe000_ed04) };
const CCR: Reg<u32, RW> = unsafe { Reg::new(0xe000_ed14) };
const SHPR3: Reg<u32, RW> = unsafe { Reg::new(0xe000_ed20) };
const CFSR: Reg<u32, RW> = unsafe { Reg::new(0xe000_ed28) };

const PENDSVSET: u32 = 1 << 28;
/// HardFault and NMI may use the guard of the stack they run on.
const CCR_STKOFHFNMIGN: u32 = 1 << 10;
const CFSR_STKOF: u32 = 1 << 20;
const PENDSV_LOWEST: u32 = 0xff << 16;

const THUMB: u32 = 1 << 24;
/// To Thread mode on PSP, Secure, without the state of the FPU.
const EXC_RETURN_THREAD: u32 = 0xffff_fffd;
const EXC_RETURN_SPSEL: usize = 1 << 2;
const EXC_RETURN_MODE: usize = 1 << 3;
const EXC_RETURN_NO_FPU: usize = 1 << 4;
const FRAME: usize = 32;
const FPU_FRAME: usize = 72;
/// What PendSV saves: EXC_RETURN, a word for alignment, R4 to R11 and S16 to S31.
const SOFTWARE_FRAME: usize = 40 + 64;
/// What the hardware saves, with the FPU and an alignment word, and PendSV.
pub const SWITCH_FRAME: usize = FRAME + FPU_FRAME + 4 + SOFTWARE_FRAME;

/// What PendSV and HardFault call. Set by `init`, so that a program without
/// the kernel does not contain it. HardFault just stops if it is 0.
#[unsafe(no_mangle)]
static mut __devkit_switch: usize = 0;
#[unsafe(no_mangle)]
static mut __devkit_hard_fault: usize = 0;

/// Allows for switches on this core.
///
/// # Safety
/// Called once on each core, with interrupts off.
pub unsafe fn init() {
    unsafe {
        (&raw mut __devkit_switch).write_volatile(devkit::platform::switch as *const () as usize);
        (&raw mut __devkit_hard_fault).write_volatile(hard_fault as *const () as usize);
    }
    SHPR3.modify(|w| *w |= PENDSV_LOWEST);
    CCR.modify(|w| *w |= CCR_STKOFHFNMIGN);
    sync();
}

/// Guards the start of the stack for interrupts, which the caller has to be
/// on, or MSP has to be no longer.
///
/// # Safety
/// Nothing may access the guard.
pub unsafe fn guard_interrupt_stack(start: usize) {
    unsafe { asm!("msr MSPLIM, {}", in(reg) start + STACK_GUARD, options(nomem, nostack, preserves_flags)) };
}

/// Uses another stack for interrupts, whose start it guards, but leaves the
/// caller on the one it has.
///
/// # Safety
/// Called once after `init`, with interrupts off.
#[inline(never)]
pub unsafe fn split_stack(interrupt_stack_start: usize, interrupt_stack_end: usize) {
    unsafe {
        // Keeps CONTROL.FPCA, or the caller's registers of the FPU would not
        // be saved on a switch.
        asm!(
            "mrs {sp}, MSP",
            "msr PSP, {sp}",
            "mrs {control}, CONTROL",
            "orr {control}, {control}, #2",
            "msr CONTROL, {control}",
            "isb",
            "msr MSP, {interrupt_sp}",
            sp = out(reg) _,
            control = out(reg) _,
            interrupt_sp = in(reg) interrupt_stack_end,
            options(preserves_flags),
        );
        guard_interrupt_stack(interrupt_stack_start);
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
#[devkit::code(kernel)]
pub unsafe fn guard_stack(start: usize) {
    // PSPLIM only checks SP, not the stores of PendSV below it, so their room
    // stays above the limit.
    let limit = start + STACK_GUARD + SOFTWARE_FRAME;
    unsafe { asm!("msr PSPLIM, {}", in(reg) limit, options(nomem, nostack, preserves_flags)) };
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
    // EXC_RETURN, a word that keeps the frame aligned and R4 to R11, which
    // PendSV restores, then R0 to R3, R12, LR, PC and xPSR.
    let mut frame = [0; 18];
    frame[0] = EXC_RETURN_THREAD;
    frame[10] = arg.expose_provenance() as u32;
    // Without bit 0, which is in xPSR.
    frame[16] = entry as *const () as u32 & !1;
    frame[17] = THUMB;
    let sp = (stack_end & !7) - size_of_val(&frame);
    unsafe { with_exposed_provenance_mut::<[u32; 18]>(sp).write(frame) };
    sp
}

unsafe extern "C" {
    pub(crate) fn PendSV();
    pub(crate) fn HardFault();
}

// The registers of the FPU are only saved if the thread used it, which bit 4
// of EXC_RETURN tells. Storing them makes the hardware save the others, for
// which it left room.
global_asm!(
    ".section .code.kernel.PendSV, \"ax\"",
    ".global PendSV",
    ".type PendSV, %function",
    ".thumb_func",
    "PendSV:",
    "mrs r0, PSP",
    "tst lr, #0x10",
    "it eq",
    "vstmdbeq r0!, {{s16-s31}}",
    "mov r2, lr",
    "stmdb r0!, {{r2-r11}}",
    "ldr r1, =__devkit_switch",
    "ldr r1, [r1]",
    "blx r1",
    "ldmia r0!, {{r2-r11}}",
    "tst r2, #0x10",
    "it eq",
    "vldmiaeq r0!, {{s16-s31}}",
    "msr PSP, r0",
    "bx r2",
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
    "stmia r0!, {{r4-r11}}",
    "mov r1, sp",
    "stmia r0!, {{r1, lr}}",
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
    "tst lr, #4",
    "it ne",
    "mrsne r0, PSP",
    "mov r1, lr",
    "push {{r4-r11}}",
    "mov r2, sp",
    "bx r3",
    ".ltorg",
    ".size HardFault, . - HardFault",
);

/// `frame` is where R0 to R3, R12, LR, PC and xPSR were saved.
unsafe extern "C" fn hard_fault(frame: *const u32, exc_return: usize, saved: &Saved) -> ! {
    let in_handler = exc_return & EXC_RETURN_MODE == 0;
    let cfsr = CFSR.read();
    // Then the frame was not saved, and the stack pointer stopped at the limit.
    if cfsr & CFSR_STKOF != 0 {
        let limit: usize;
        unsafe {
            if exc_return & EXC_RETURN_SPSEL != 0 {
                asm!("mrs {}, PSPLIM", out(reg) limit, options(nomem, nostack, preserves_flags));
            } else {
                asm!("mrs {}, MSPLIM", out(reg) limit, options(nomem, nostack, preserves_flags));
            }
        }
        devkit::platform::fault(
            limit,
            in_handler,
            format_args!("HardFault: stack overflow, SP {limit:08x}, the other registers could not be saved\n{saved}"),
        );
    }
    let [r0, r1, r2, r3, r12, lr, pc, xpsr] = unsafe { frame.cast::<[u32; 8]>().read_volatile() };
    let fpu = if exc_return & EXC_RETURN_NO_FPU == 0 { FPU_FRAME } else { 0 };
    // Bit 9 is set if a word was skipped to align the frame.
    let sp = frame.addr() + FRAME + fpu + (xpsr >> 9 & 1) as usize * 4;
    devkit::platform::fault(
        sp,
        in_handler,
        format_args!(
            "HardFault: PC {pc:08x} LR {lr:08x} SP {sp:08x} xPSR {xpsr:08x} CFSR {cfsr:08x}\n\
             R0 {r0:08x} R1 {r1:08x} R2 {r2:08x} R3 {r3:08x} R12 {r12:08x}\n{saved}"
        ),
    )
}

pub fn idle() {
    unsafe { asm!("dsb", "wfi", options(nostack, preserves_flags)) };
}

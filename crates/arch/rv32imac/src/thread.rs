/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Traps and switching between threads. See the README for how traps use
 * mscratch and the stacks.
 */

use core::arch::{asm, global_asm};
use core::ops::Range;
use core::ptr::{with_exposed_provenance, with_exposed_provenance_mut};
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use devkit_core::code;
use devkit_core::platform::STACK_GUARD;

/// mepc, then x1 to x31, of which x2 is the stack pointer before the trap.
const FRAME_WORDS: usize = 32;
const FRAME: usize = FRAME_WORDS * 4;
/// What a switch saves on a thread's stack.
pub const SWITCH_FRAME: usize = FRAME;
const SP: usize = 2;
const A0: usize = 10;
const MCAUSE_INTERRUPT: usize = 1 << 31;
const MSTATUS_MPP_MACHINE: usize = 3 << 11;
const MSTATUS_MPIE: usize = 1 << 7;
const STACK_ALIGN: usize = 16;

type Frame = [usize; FRAME_WORDS];

static SWITCH: AtomicBool = AtomicBool::new(false);
/// The lowest stack pointers of the thread that runs and of handlers.
static THREAD_LIMIT: AtomicUsize = AtomicUsize::new(0);
static INTERRUPT_LIMIT: AtomicUsize = AtomicUsize::new(0);
/// The stack pointer of the thread that the trap being handled interrupted.
static INTERRUPTED_SP: AtomicUsize = AtomicUsize::new(0);

unsafe extern "Rust" {
    /// Defined by the soc crate: handles CPU interrupt `irq`.
    fn __devkit_interrupt(irq: usize);
    /// Defined by the soc crate: from now on, makes the stack pointer going
    /// below `limit` interrupt.
    fn __devkit_stack_limit(limit: usize);
}

/// Sends traps to this crate, and guards the start of the stack for them.
///
/// # Safety
/// Called once, with interrupts off.
pub unsafe fn init(interrupt_stack: Range<usize>) {
    INTERRUPT_LIMIT.store(interrupt_stack.start + STACK_GUARD, Ordering::Relaxed);
    unsafe {
        (&raw mut KERNEL_SWITCH).write_volatile(devkit_core::platform::switch as *const () as usize);
        asm!(
            "csrw mtvec, {vectors}",
            "csrw mscratch, {sp}",
            vectors = in(reg) (&raw const __devkit_vectors).addr() | 1,
            sp = in(reg) interrupt_stack.end,
            options(nostack, preserves_flags),
        );
    }
}

/// See `Platform::guard_stack`. Takes effect when the trap being handled
/// returns, or now if none is.
///
/// # Safety
/// As for that.
#[code(kernel)]
pub unsafe fn guard_stack(start: usize) {
    let limit = start + STACK_GUARD;
    THREAD_LIMIT.store(limit, Ordering::Relaxed);
    if !is_handling() {
        unsafe { __devkit_stack_limit(limit) };
    }
}

/// The stack pointer of the thread that the trap being handled interrupted.
pub fn interrupted_sp() -> usize {
    INTERRUPTED_SP.load(Ordering::Relaxed)
}

/// Whether a trap is being handled.
#[inline(always)]
pub fn is_handling() -> bool {
    let mscratch: usize;
    unsafe { asm!("csrr {}, mscratch", out(reg) mscratch, options(nomem, nostack, preserves_flags)) };
    mscratch == 0
}

/// Switches threads as the current trap ends, or as the next one does if no
/// trap is being handled. The soc makes sure there is one.
#[code(kernel)]
pub fn request_switch() {
    SWITCH.store(true, Ordering::Relaxed);
}

/// See `Platform::init_context`.
///
/// # Safety
/// As for that.
pub unsafe fn init_context(stack_end: usize, entry: extern "C" fn(*mut ()) -> !, arg: *mut ()) -> usize {
    let end = stack_end & !(STACK_ALIGN - 1);
    let mut frame: Frame = [0; FRAME_WORDS];
    frame[0] = entry as *const () as usize;
    frame[SP] = end;
    frame[A0] = arg.expose_provenance();
    let sp = end - FRAME;
    unsafe { with_exposed_provenance_mut::<Frame>(sp).write(frame) };
    sp
}

pub fn idle() {
    unsafe { asm!("wfi", options(nostack, preserves_flags)) };
}

unsafe extern "C" {
    static __devkit_vectors: u8;
}

global_asm!(
    ".section .code.kernel.__devkit_vectors, \"ax\"",
    ".balign 256",
    ".global __devkit_vectors",
    "__devkit_vectors:",
    ".rept 32",
    "j __devkit_trap",
    ".endr",
    "__devkit_trap:",
    "csrrw sp, mscratch, sp",
    "bnez sp, 1f",
    "csrrw sp, mscratch, sp",
    "addi sp, sp, -{frame}",
    "sw t0, 20(sp)",
    "addi t0, sp, {frame}",
    "sw t0, 8(sp)",
    "li t0, 1",
    "j 2f",
    "1:",
    "addi sp, sp, -{frame}",
    "sw t0, 20(sp)",
    "csrr t0, mscratch",
    "sw t0, 8(sp)",
    "csrw mscratch, zero",
    "li t0, 0",
    "2:",
    "sw x1, 4(sp)",
    "sw x3, 12(sp)",
    "sw x4, 16(sp)",
    "sw x6, 24(sp)",
    "sw x7, 28(sp)",
    "sw x8, 32(sp)",
    "sw x9, 36(sp)",
    "sw x10, 40(sp)",
    "sw x11, 44(sp)",
    "sw x12, 48(sp)",
    "sw x13, 52(sp)",
    "sw x14, 56(sp)",
    "sw x15, 60(sp)",
    "sw x16, 64(sp)",
    "sw x17, 68(sp)",
    "sw x18, 72(sp)",
    "sw x19, 76(sp)",
    "sw x20, 80(sp)",
    "sw x21, 84(sp)",
    "sw x22, 88(sp)",
    "sw x23, 92(sp)",
    "sw x24, 96(sp)",
    "sw x25, 100(sp)",
    "sw x26, 104(sp)",
    "sw x27, 108(sp)",
    "sw x28, 112(sp)",
    "sw x29, 116(sp)",
    "sw x30, 120(sp)",
    "sw x31, 124(sp)",
    "csrr a0, mepc",
    "sw a0, 0(sp)",
    "mv a0, sp",
    "mv a1, t0",
    "call {handle}",
    // Only traps from threads return.
    "lw t0, 0(sp)",
    "csrw mepc, t0",
    "lw t0, 8(sp)",
    "csrw mscratch, t0",
    "li t0, {mpp_mpie}",
    "csrs mstatus, t0",
    "lw x1, 4(sp)",
    "lw x3, 12(sp)",
    "lw x4, 16(sp)",
    "lw x5, 20(sp)",
    "lw x6, 24(sp)",
    "lw x7, 28(sp)",
    "lw x8, 32(sp)",
    "lw x9, 36(sp)",
    "lw x10, 40(sp)",
    "lw x11, 44(sp)",
    "lw x12, 48(sp)",
    "lw x13, 52(sp)",
    "lw x14, 56(sp)",
    "lw x15, 60(sp)",
    "lw x16, 64(sp)",
    "lw x17, 68(sp)",
    "lw x18, 72(sp)",
    "lw x19, 76(sp)",
    "lw x20, 80(sp)",
    "lw x21, 84(sp)",
    "lw x22, 88(sp)",
    "lw x23, 92(sp)",
    "lw x24, 96(sp)",
    "lw x25, 100(sp)",
    "lw x26, 104(sp)",
    "lw x27, 108(sp)",
    "lw x28, 112(sp)",
    "lw x29, 116(sp)",
    "lw x30, 120(sp)",
    "lw x31, 124(sp)",
    "addi sp, sp, {frame}",
    "csrrw sp, mscratch, sp",
    "mret",
    frame = const FRAME,
    mpp_mpie = const MSTATUS_MPP_MACHINE | MSTATUS_MPIE,
    handle = sym handle,
);

/// The kernel's `switch`. Set by `init`, so that a program without the kernel
/// does not contain it.
static mut KERNEL_SWITCH: usize = 0;

#[code(kernel)]
unsafe extern "C" fn handle(frame: *mut Frame, in_handler: bool) {
    let mcause: usize;
    unsafe { asm!("csrr {}, mcause", out(reg) mcause, options(nomem, nostack, preserves_flags)) };
    if in_handler || mcause & MCAUSE_INTERRUPT == 0 {
        fault(frame, in_handler, mcause);
    }
    unsafe {
        INTERRUPTED_SP.store((*frame)[SP], Ordering::Relaxed);
        __devkit_stack_limit(INTERRUPT_LIMIT.load(Ordering::Relaxed));
        __devkit_interrupt(mcause & !MCAUSE_INTERRUPT);
        if SWITCH.swap(false, Ordering::Relaxed) {
            switch(frame);
        }
        __devkit_stack_limit(THREAD_LIMIT.load(Ordering::Relaxed));
    }
}

/// Moves the frame of the thread that was interrupted to its stack, and that
/// of the thread to continue from its stack.
#[code(kernel)]
unsafe fn switch(frame: *mut Frame) {
    let switch = unsafe { (&raw const KERNEL_SWITCH).read_volatile() };
    if switch == 0 {
        return;
    }
    let switch: unsafe extern "C" fn(usize) -> usize = unsafe { core::mem::transmute(switch) };
    unsafe {
        let sp = (*frame)[SP] - FRAME;
        if sp < THREAD_LIMIT.load(Ordering::Relaxed) {
            devkit_core::platform::fault(sp, false, format_args!("no room on the stack to switch threads\n"));
        }
        with_exposed_provenance_mut::<Frame>(sp).write(frame.read());
        let next = switch(sp);
        frame.write(with_exposed_provenance::<Frame>(next).read());
    }
}

fn fault(frame: *mut Frame, in_handler: bool, mcause: usize) -> ! {
    let mtval: usize;
    unsafe { asm!("csrr {}, mtval", out(reg) mtval, options(nomem, nostack, preserves_flags)) };
    let f = unsafe { frame.read() };
    let sp = f[SP];
    devkit_core::platform::fault(
        sp,
        in_handler,
        format_args!(
            "exception {mcause}: PC {:08x} RA {:08x} SP {sp:08x} MTVAL {mtval:08x}\n\
             A0 {:08x} A1 {:08x} A2 {:08x} A3 {:08x} T0 {:08x} T1 {:08x}\n",
            f[0], f[1], f[10], f[11], f[12], f[13], f[5], f[6],
        ),
    )
}

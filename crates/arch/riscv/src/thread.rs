/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Traps and switching between threads. See the README for how traps use
 * mscratch and the stacks.
 */

use core::arch::{asm, global_asm};
use core::fmt;
use core::ops::Range;
use core::ptr::{null_mut, with_exposed_provenance, with_exposed_provenance_mut};
use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize, Ordering};

use devkit::code;
use devkit::platform::STACK_GUARD;

/// The most harts that the state of traps is kept for.
const HARTS: usize = 8;
const REGBYTES: usize = size_of::<usize>();
/// Whether threads have the registers of the F extension.
pub const HAS_FPU: bool = cfg!(target_feature = "f");

/// Whether threads have registers beyond the ISA's, which the soc saves.
const HAS_EXTRA: bool = cfg!(riscv_extra_registers);
/// The room for what `__devkit_extra_save` saves.
pub const EXTRA_AREA_SIZE: usize = if HAS_EXTRA { 224 } else { 0 };

/// mepc, then x1 to x31, of which x2 is the stack pointer before the trap.
/// With registers beyond those, then the thread's mstatus.FS, where they are
/// kept, and the state of the extra ones, and room to keep the stack aligned.
const FRAME_WORDS: usize = if AREA_SIZE > 0 { 36 } else { 32 };
const FRAME: usize = FRAME_WORDS * REGBYTES;
const SP: usize = 2;
const A0: usize = 10;
const FS: usize = 32;
const AREA: usize = 33;
const EXTRA: usize = 34;
/// f0 to f31 and fcsr, rounded up to keep the stack aligned.
const FP_AREA_SIZE: usize = if HAS_FPU { 144 } else { 0 };
/// The FPU's registers, then the extra ones.
const AREA_SIZE: usize = FP_AREA_SIZE + EXTRA_AREA_SIZE;
/// What a switch saves on a thread's stack, and what `init_context` keeps at
/// the end of each for its FPU and extra registers.
pub const SWITCH_FRAME: usize = FRAME + AREA_SIZE;
const MCAUSE_INTERRUPT: usize = 1 << (usize::BITS - 1);
/// The interrupt's number: the exception code of the CLIC's mcause, or all the
/// rest of the core's own.
const MCAUSE_CODE: usize = if cfg!(riscv_clic) { 0xfff } else { !MCAUSE_INTERRUPT };
/// Vectored for the core's own interrupts, which needs 32 vectors, or the
/// CLIC's mode, where all traps that are not vectored go to the base.
const MTVEC_MODE: usize = if cfg!(riscv_clic) { 3 } else { 1 };
const MSTATUS_MPP_MACHINE: usize = 3 << 11;
const MSTATUS_MPIE: usize = 1 << 7;
const FS_MASK: usize = 3 << 13;
pub(crate) const FS_INITIAL: usize = 1 << 13;
const FS_CLEAN: usize = 2 << 13;
const FS_DIRTY: usize = 3 << 13;
/// The states of the extra registers, as those of mstatus.FS.
const EXTRA_INITIAL: usize = 1;
const EXTRA_CLEAN: usize = 2;
const EXTRA_DIRTY: usize = 3;
const STACK_ALIGN: usize = 16;

type Frame = [usize; FRAME_WORDS];

/// What traps keep for each hart, which mscratch points to. The words, by
/// index:
const INTERRUPT_END: usize = 0;
/// How many traps are being handled, one in another.
const HANDLING: usize = 1;
/// t0 to t2 of what trapped, while they are moved.
const SAVED_T0: usize = 2;
const SAVED_T1: usize = 3;
const SAVED_T2: usize = 4;
/// The lowest stack pointer of the thread that runs.
const THREAD_LIMIT: usize = 5;
const HART_WORDS: usize = 6;

#[repr(C)]
struct Hart([AtomicUsize; HART_WORDS]);

/// `Reset` points mscratch to the first.
#[unsafe(no_mangle)]
static __devkit_harts: [Hart; HARTS] = [const { Hart([const { AtomicUsize::new(0) }; HART_WORDS]) }; HARTS];

static SWITCH: [AtomicBool; HARTS] = [const { AtomicBool::new(false) }; HARTS];
/// The lowest stack pointer of handlers.
static INTERRUPT_LIMIT: [AtomicUsize; HARTS] = [const { AtomicUsize::new(0) }; HARTS];
/// The stack pointer of the thread that the trap being handled interrupted.
static INTERRUPTED_SP: [AtomicUsize; HARTS] = [const { AtomicUsize::new(0) }; HARTS];

#[repr(C, align(16))]
struct Area([u32; AREA_SIZE / 4]);

/// Where the FPU and extra registers of the main thread are kept, which does
/// not start with `init_context`.
static mut MAIN_AREA: Area = Area([0; AREA_SIZE / 4]);
/// Where those of the thread that runs on each hart are kept; null if it may
/// not use them.
static AREA_OF: [AtomicPtr<u32>; HARTS] = {
    let mut harts = [const { AtomicPtr::new(null_mut()) }; HARTS];
    harts[0] = AtomicPtr::new(&raw mut MAIN_AREA as *mut u32);
    harts
};

unsafe extern "Rust" {
    /// Defined by the soc crate: handles CPU interrupt `irq`.
    fn __devkit_interrupt(irq: usize);
    /// Defined by the soc crate: from now on, makes the stack pointer going
    /// below `limit` interrupt.
    fn __devkit_stack_limit(limit: usize);
}

// Defined by the soc crate with `riscv.extra_registers`. See the README.
unsafe extern "C" {
    fn __devkit_extra_off() -> usize;
    fn __devkit_extra_on(state: usize);
    fn __devkit_extra_save(area: *mut u32);
    fn __devkit_extra_restore(area: *const u32);
}

#[inline(always)]
fn hart() -> usize {
    let id: usize;
    unsafe { asm!("csrr {}, mhartid", out(reg) id, options(nomem, nostack, preserves_flags)) };
    id
}

/// The calling hart's.
#[inline(always)]
fn state() -> &'static Hart {
    let hart: *const Hart;
    unsafe { asm!("csrr {}, mscratch", out(reg) hart, options(nomem, nostack, preserves_flags)) };
    unsafe { &*hart }
}

/// Sends the calling hart's traps to this crate, and guards the start of its
/// stack for them. Threads may use the FPU and the extra registers from now on.
///
/// # Safety
/// Called once on each hart, with interrupts off.
pub unsafe fn init(interrupt_stack: Range<usize>) {
    let hart = hart();
    assert!(hart < HARTS, "hart {hart} is beyond those that traps are kept for");
    INTERRUPT_LIMIT[hart].store(interrupt_stack.start + STACK_GUARD, Ordering::Relaxed);
    let state = &__devkit_harts[hart];
    state.0[INTERRUPT_END].store(interrupt_stack.end, Ordering::Relaxed);
    state.0[HANDLING].store(0, Ordering::Relaxed);
    unsafe {
        (&raw mut KERNEL_SWITCH).write_volatile(devkit::platform::switch as *const () as usize);
        asm!(
            "csrw mtvec, {vectors}",
            "csrw mscratch, {state}",
            vectors = in(reg) (&raw const __devkit_vectors).addr() | MTVEC_MODE,
            state = in(reg) state,
            options(nostack, preserves_flags),
        );
        if HAS_FPU {
            asm!("csrs mstatus, {}", in(reg) FS_INITIAL, options(nostack, preserves_flags));
        }
        if HAS_EXTRA {
            __devkit_extra_on(EXTRA_INITIAL);
        }
    }
}

/// See `Platform::guard_stack`. Takes effect when the trap being handled
/// returns, or when `leave_interrupt_stack` leaves the stack for interrupts,
/// or now.
///
/// # Safety
/// As for that.
#[code(kernel)]
pub unsafe fn guard_stack(start: usize) {
    let limit = start + STACK_GUARD;
    state().0[THREAD_LIMIT].store(limit, Ordering::Relaxed);
    if !is_handling() && !on_interrupt_stack() {
        unsafe { __devkit_stack_limit(limit) };
    }
}

/// Whether the caller runs on the stack for interrupts outside of a trap, as a
/// hart that has just started does.
#[inline(always)]
fn on_interrupt_stack() -> bool {
    let sp: usize;
    unsafe { asm!("mv {}, sp", out(reg) sp, options(nomem, nostack, preserves_flags)) };
    let start = INTERRUPT_LIMIT[hart()].load(Ordering::Relaxed) - STACK_GUARD;
    (start..state().0[INTERRUPT_END].load(Ordering::Relaxed)).contains(&sp)
}

extern "C" fn guard_thread_stack() {
    unsafe { __devkit_stack_limit(state().0[THREAD_LIMIT].load(Ordering::Relaxed)) };
}

/// The stack pointer of the thread that the trap being handled interrupted.
pub fn interrupted_sp() -> usize {
    INTERRUPTED_SP[hart()].load(Ordering::Relaxed)
}

/// Whether a trap is being handled.
#[inline(always)]
pub fn is_handling() -> bool {
    state().0[HANDLING].load(Ordering::Relaxed) != 0
}

/// Switches threads as the current trap ends, or as the next one does if no
/// trap is being handled. The soc makes sure there is one.
#[code(kernel)]
pub fn request_switch() {
    SWITCH[hart()].store(true, Ordering::Relaxed);
}

/// See `Platform::init_context`. The end of the stack keeps the thread's FPU
/// and extra registers, if there are any.
///
/// # Safety
/// As for that.
pub unsafe fn init_context(stack_end: usize, entry: extern "C" fn(*mut ()) -> !, arg: *mut ()) -> usize {
    let area = (stack_end - AREA_SIZE) & !(STACK_ALIGN - 1);
    let end = area;
    let mut frame: Frame = [0; FRAME_WORDS];
    frame[0] = entry as *const () as usize;
    frame[SP] = end;
    frame[A0] = arg.expose_provenance();
    if AREA_SIZE > 0 {
        frame[AREA] = area;
    }
    if HAS_FPU {
        frame[FS] = FS_INITIAL;
    }
    if HAS_EXTRA {
        frame[EXTRA] = EXTRA_INITIAL;
    }
    let sp = end - FRAME;
    unsafe { with_exposed_provenance_mut::<Frame>(sp).write(frame) };
    sp
}

/// Leaves the stack in use to interrupts, as `init` made it theirs, turns them
/// on and calls `entry` with null on another one, whose guard `guard_stack`
/// set.
///
/// # Safety
/// Called once after `init` on the calling hart, with interrupts off.
/// `stack_end` is the end of a stack not in use.
pub unsafe fn leave_interrupt_stack(stack_end: usize, entry: extern "C" fn(*mut ()) -> !) -> ! {
    unsafe {
        asm!(
            "mv sp, t1",
            "call {guard}",
            "csrsi mstatus, 8",
            "li a0, 0",
            "jr s2",
            guard = sym guard_thread_stack,
            in("t1") stack_end & !(STACK_ALIGN - 1),
            in("s2") entry,
            options(noreturn),
        )
    }
}

pub fn idle() {
    unsafe { asm!("wfi", options(nostack, preserves_flags)) };
}

unsafe extern "C" {
    static __devkit_vectors: u8;
    /// Stores the return address as the PC, the stack pointer and s0 to s11.
    fn __devkit_registers(frame: *mut Frame);
    fn __devkit_fp_save(area: *mut u32);
    fn __devkit_fp_restore(area: *const u32);
}

// Registers are saved by number with `SX` and `LX`, which have the width of the
// harts' registers. The stack pointer only moves between stacks while the
// soc's monitor of it is off: `__devkit_stack_monitor_off` and `_on`, called
// with `jal t1`, may only change t0 and t2, and `_on` takes the limit in t2.
global_asm!(
    ".equ REGBYTES, {regbytes}",
    ".macro SX r, o",
    ".if REGBYTES == 4",
    "sw \\r, \\o",
    ".else",
    "sd \\r, \\o",
    ".endif",
    ".endm",
    ".macro LX r, o",
    ".if REGBYTES == 4",
    "lw \\r, \\o",
    ".else",
    "ld \\r, \\o",
    ".endif",
    ".endm",
    ".section .code.kernel.__devkit_vectors, \"ax\"",
    ".if {clic}",
    ".balign 64",
    ".global __devkit_vectors",
    "__devkit_vectors:",
    "j __devkit_trap",
    ".else",
    ".balign 256",
    ".global __devkit_vectors",
    "__devkit_vectors:",
    ".rept 32",
    "j __devkit_trap",
    ".endr",
    ".endif",
    "__devkit_trap:",
    "csrrw t0, mscratch, t0",
    "SX t1, ({t1}*REGBYTES)(t0)",
    "csrrw t1, mscratch, t0",
    "SX t1, ({t0}*REGBYTES)(t0)",
    "SX t2, ({t2}*REGBYTES)(t0)",
    "jal t1, __devkit_stack_monitor_off",
    "csrr t0, mscratch",
    "LX t2, ({handling}*REGBYTES)(t0)",
    "bnez t2, 1f",
    "mv t1, sp",
    "LX sp, ({end}*REGBYTES)(t0)",
    "li t2, 1",
    "SX t2, ({handling}*REGBYTES)(t0)",
    "addi sp, sp, -{frame}",
    "li t2, 0",
    "j 2f",
    // A trap in a handler, which is already on the stack for interrupts.
    "1:",
    "addi t2, t2, 1",
    "SX t2, ({handling}*REGBYTES)(t0)",
    "addi sp, sp, -{frame}",
    "addi t1, sp, {frame}",
    "li t2, 1",
    "2:",
    "SX t1, (2*REGBYTES)(sp)",
    "LX t1, ({t0}*REGBYTES)(t0)",
    "SX t1, (5*REGBYTES)(sp)",
    "LX t1, ({t1}*REGBYTES)(t0)",
    "SX t1, (6*REGBYTES)(sp)",
    "mv t1, t2",
    "LX t2, ({t2}*REGBYTES)(t0)",
    "SX t2, (7*REGBYTES)(sp)",
    "mv t0, t1",
    ".irp n, 1,3,4,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31",
    "SX x\\n, (\\n*REGBYTES)(sp)",
    ".endr",
    "csrr a0, mepc",
    "SX a0, 0(sp)",
    // Handlers run with the FPU off; the thread's state comes back on return.
    ".if {fpu}",
    "csrr a0, mstatus",
    "li a1, {fs_mask}",
    "and a0, a0, a1",
    "SX a0, ({fs}*REGBYTES)(sp)",
    "csrc mstatus, a1",
    ".endif",
    "mv a0, sp",
    "mv a1, t0",
    "mv s1, t0",
    "call {handle}",
    "bnez s1, 3f",
    "LX t0, 0(sp)",
    "csrw mepc, t0",
    "li t0, {mpp_mpie}",
    "csrs mstatus, t0",
    ".if {fpu}",
    "LX t0, ({fs}*REGBYTES)(sp)",
    "csrs mstatus, t0",
    ".endif",
    ".irp n, 1,3,4,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31",
    "LX x\\n, (\\n*REGBYTES)(sp)",
    ".endr",
    "jal t1, __devkit_stack_monitor_off",
    "csrr t0, mscratch",
    "LX t1, (5*REGBYTES)(sp)",
    "SX t1, ({t0}*REGBYTES)(t0)",
    "LX t1, (6*REGBYTES)(sp)",
    "SX t1, ({t1}*REGBYTES)(t0)",
    "LX t1, (7*REGBYTES)(sp)",
    "SX t1, ({t2}*REGBYTES)(t0)",
    "SX zero, ({handling}*REGBYTES)(t0)",
    "LX sp, (2*REGBYTES)(sp)",
    "LX t2, ({limit}*REGBYTES)(t0)",
    "jal t1, __devkit_stack_monitor_on",
    "csrr t0, mscratch",
    "LX t1, ({t1}*REGBYTES)(t0)",
    "LX t2, ({t2}*REGBYTES)(t0)",
    "LX t0, ({t0}*REGBYTES)(t0)",
    "mret",
    // An interrupt that preempted a handler, which goes on on the same stack,
    // with the same limit and interrupts on.
    "3:",
    "csrr t0, mscratch",
    "LX t1, ({handling}*REGBYTES)(t0)",
    "addi t1, t1, -1",
    "SX t1, ({handling}*REGBYTES)(t0)",
    "LX t0, 0(sp)",
    "csrw mepc, t0",
    "li t0, {mpp_mpie}",
    "csrs mstatus, t0",
    ".irp n, 1,3,4,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31",
    "LX x\\n, (\\n*REGBYTES)(sp)",
    ".endr",
    "LX t0, (5*REGBYTES)(sp)",
    "LX sp, (2*REGBYTES)(sp)",
    "mret",
    ".if {fpu}",
    ".global __devkit_fp_save",
    "__devkit_fp_save:",
    "li t0, {fs_initial}",
    "csrs mstatus, t0",
    ".irp n, 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31",
    "fsw f\\n, (\\n*4)(a0)",
    ".endr",
    "frcsr t1",
    "sw t1, 128(a0)",
    "li t0, {fs_mask}",
    "csrc mstatus, t0",
    "ret",
    ".global __devkit_fp_restore",
    "__devkit_fp_restore:",
    "li t0, {fs_initial}",
    "csrs mstatus, t0",
    ".irp n, 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31",
    "flw f\\n, (\\n*4)(a0)",
    ".endr",
    "lw t1, 128(a0)",
    "fscsr t1",
    "li t0, {fs_mask}",
    "csrc mstatus, t0",
    "ret",
    ".endif",
    ".section .text.__devkit_registers, \"ax\"",
    ".global __devkit_registers",
    "__devkit_registers:",
    "SX ra, 0(a0)",
    ".irp n, 2,8,9,18,19,20,21,22,23,24,25,26,27",
    "SX x\\n, (\\n*REGBYTES)(a0)",
    ".endr",
    "ret",
    regbytes = const REGBYTES,
    clic = const cfg!(riscv_clic) as usize,
    fpu = const HAS_FPU as usize,
    frame = const FRAME,
    fs = const FS,
    fs_mask = const FS_MASK,
    fs_initial = const FS_INITIAL,
    mpp_mpie = const MSTATUS_MPP_MACHINE | MSTATUS_MPIE,
    end = const INTERRUPT_END,
    handling = const HANDLING,
    t0 = const SAVED_T0,
    t1 = const SAVED_T1,
    t2 = const SAVED_T2,
    limit = const THREAD_LIMIT,
    handle = sym handle,
);

/// The kernel's `switch`. Set by `init`, so that a program without the kernel
/// does not contain it.
static mut KERNEL_SWITCH: usize = 0;

#[code(kernel)]
unsafe extern "C" fn handle(frame: *mut Frame, in_handler: bool) {
    let mcause: usize;
    unsafe { asm!("csrr {}, mcause", out(reg) mcause, options(nomem, nostack, preserves_flags)) };
    if mcause & MCAUSE_INTERRUPT == 0 {
        fault(frame, in_handler, mcause);
    }
    let hart = hart();
    unsafe {
        if !in_handler {
            INTERRUPTED_SP[hart].store((*frame)[SP], Ordering::Relaxed);
            if HAS_EXTRA {
                (*frame)[EXTRA] = __devkit_extra_off();
            }
        }
        __devkit_stack_limit(INTERRUPT_LIMIT[hart].load(Ordering::Relaxed));
        __devkit_interrupt(mcause & MCAUSE_CODE);
        if !in_handler {
            if SWITCH[hart].swap(false, Ordering::Relaxed) {
                switch(frame, hart);
            }
            if HAS_EXTRA {
                __devkit_extra_on((*frame)[EXTRA]);
            }
        }
    }
}

/// Moves the frame of the thread that was interrupted to its stack, and that
/// of the thread to continue from its stack. The FPU and extra registers of the
/// one that was interrupted are kept if it changed them, and those of the next
/// restored if it has any.
#[code(kernel)]
unsafe fn switch(frame: *mut Frame, hart: usize) {
    let switch = unsafe { (&raw const KERNEL_SWITCH).read_volatile() };
    if switch == 0 {
        return;
    }
    let switch: unsafe extern "C" fn(usize) -> usize = unsafe { core::mem::transmute(switch) };
    unsafe {
        let sp = (*frame)[SP] - FRAME;
        if sp < state().0[THREAD_LIMIT].load(Ordering::Relaxed) {
            let registers = Interrupted(*frame);
            devkit::platform::fault(sp, false, format_args!("no room on the stack to switch threads\n{registers}"));
        }
        if AREA_SIZE > 0 {
            let area = AREA_OF[hart].load(Ordering::Relaxed);
            let fp_dirty = HAS_FPU && (*frame)[FS] == FS_DIRTY;
            let extra_dirty = HAS_EXTRA && (*frame)[EXTRA] == EXTRA_DIRTY;
            if (fp_dirty || extra_dirty) && area.is_null() {
                let what = if fp_dirty { "the FPU" } else { "the extra registers" };
                let registers = Interrupted(*frame);
                let what = format_args!("a thread that has no room for them used {what}\n{registers}");
                devkit::platform::fault(sp, false, what);
            }
            if fp_dirty {
                __devkit_fp_save(area);
                (*frame)[FS] = FS_CLEAN;
            }
            if extra_dirty {
                __devkit_extra_save(area.byte_add(FP_AREA_SIZE));
                (*frame)[EXTRA] = EXTRA_CLEAN;
            }
            (*frame)[AREA] = area.expose_provenance();
        }
        with_exposed_provenance_mut::<Frame>(sp).write(frame.read());
        let next = switch(sp);
        frame.write(with_exposed_provenance::<Frame>(next).read());
        if AREA_SIZE > 0 {
            let area = with_exposed_provenance_mut::<u32>((*frame)[AREA]);
            AREA_OF[hart].store(area, Ordering::Relaxed);
            if HAS_FPU && (*frame)[FS] == FS_CLEAN {
                __devkit_fp_restore(area);
            }
            if HAS_EXTRA && (*frame)[EXTRA] == EXTRA_CLEAN {
                __devkit_extra_restore(area.byte_add(FP_AREA_SIZE));
            }
        }
    }
}

fn fault(frame: *mut Frame, in_handler: bool, mcause: usize) -> ! {
    let mtval: usize;
    unsafe { asm!("csrr {}, mtval", out(reg) mtval, options(nomem, nostack, preserves_flags)) };
    let f = unsafe { frame.read() };
    let sp = f[SP];
    devkit::platform::fault(
        sp,
        in_handler,
        format_args!(
            "exception {}: PC {:08x} RA {:08x} SP {sp:08x} MTVAL {mtval:08x}\n\
             A0 {:08x} A1 {:08x} A2 {:08x} A3 {:08x} T0 {:08x} T1 {:08x}\n{}",
            mcause & MCAUSE_CODE,
            f[0], f[1], f[10], f[11], f[12], f[13], f[5], f[6],
            Saved(&f),
        ),
    )
}

/// What functions leave as it was for their callers, in two lines.
struct Saved<'a>(&'a Frame);

impl fmt::Display for Saved<'_> {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        for (number, register) in [8, 9, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27].into_iter().enumerate() {
            let end = if number % 6 == 5 { "\n" } else { " " };
            write!(out, "S{number} {:08x}{end}", self.0[register])?;
        }
        Ok(())
    }
}

/// The registers of a thread that was interrupted, for the report of a fault.
pub struct Interrupted(Frame);

impl fmt::Display for Interrupted {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        let f = &self.0;
        write!(out, "PC {:08x} RA {:08x} SP {:08x}\n{}", f[0], f[1], f[SP], Saved(f))
    }
}

/// Those of the thread that the trap being handled interrupted.
pub fn interrupted() -> Interrupted {
    // The first trap is the one that saves at the end of the stack.
    let frame = state().0[INTERRUPT_END].load(Ordering::Relaxed) - FRAME;
    Interrupted(unsafe { with_exposed_provenance::<Frame>(frame).read() })
}

/// See `Platform::with_registers`.
#[inline(never)]
pub fn with_registers(report: &mut dyn FnMut(usize, &dyn fmt::Display)) {
    let mut f: Frame = [0; FRAME_WORDS];
    unsafe { __devkit_registers(&mut f) };
    report(f[SP], &format_args!("PC {:08x} SP {:08x}\n{}", f[0], f[SP], Saved(&f)));
}

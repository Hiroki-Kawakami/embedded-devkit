# arch_riscv

What all RISC-V cores have in common, in machine mode. The arch crates of each
ISA, such as [`arch_rv32imac`](../rv32imac/README.md), re-export it and name the
target. What the ISA has, such as the F extension, comes from the target's
features. What a SoC chooses beyond its ISA is a setting, which the SoC fixes in
its `devkit.ncl` ([configuration](../../../docs/configuration.md)):

| setting | default | cfg | |
|---|---|---|---|
| `riscv.clic` | `false` | `riscv_clic` | traps in the mode of the CLIC rather than of the core's own interrupts |
| `riscv.extra_registers` | `false` | `riscv_extra_registers` | threads have [registers beyond the ISA's](#extra-registers), which the SoC saves |

Nothing here is specific to a vendor. Registers are saved with the width of the
target's, so that 64-bit cores can use the same code.

| | |
|---|---|
| `lib.rs` | `Reset` |
| `interrupt` | `mstatus.MIE` |
| `thread` | traps, switching threads, the FPU's registers and reporting faults |
| `float.rs` | [arithmetic of `f32`](#fpu) without an FPU |
| `link.x` | the layout of sections, with `memory.x`, `code.x`, `places.x` and `copy.x` [of the target](../../../docs/configuration.md#generated-files) |

## What the SoC's crate defines

| | |
|---|---|
| `__devkit_interrupt(irq)` | handles CPU interrupt `irq`: the interrupt's number in `mcause`. It may turn `mstatus.MIE` on to be preempted, and has to turn it off before it returns |
| `__devkit_stack_limit(limit)` | from now on, makes the stack pointer going below `limit` interrupt |
| `__devkit_stack_monitor_off`, `__devkit_stack_monitor_on` | stop and start watching the stack pointer, while traps move it; in assembly, called with `jal t1`, changing only t0 and t2. `_on` takes the limit in t2 |
| `__devkit_extra_off`, `__devkit_extra_on`, `__devkit_extra_save`, `__devkit_extra_restore` | with `riscv.extra_registers`; see [below](#extra-registers) |

It calls `thread::init` on each hart when it starts, and the rest of `thread` to
implement [`Platform`](../../devkit/README.md#platform). The interrupt controller is
the SoC's: it has to make an interrupt for a switch whenever
`thread::request_switch` is called outside of a trap.

## Start

`Reset` turns interrupts off, lets threads use the FPU if there is one, sets the
stack pointer, clears `.bss`, and copies what the copy table lists: `.data`, the
[code for RAM](../../../docs/code-placement.md) and that of the other places.
Then it points `mscratch` to the first hart's state for traps, and calls
`__devkit_start`. It is in assembly, as Rust code may access memory that is not
initialized yet.

The stacks are at the end of RAM: first the one of `main`, then the one for
interrupts. The heap is what is left between them and `.bss`. The linker fails if
that is less than the smallest heap.

## Traps

Each hart has a state for traps, which `mscratch` always points to: the end of
its stack for interrupts, whether a trap is being handled, room for three
registers, and the limit of the stack of the thread that runs. A trap moves the
stack pointer to the stack for interrupts, so that all registers and `mepc` are
saved there, never on the thread's. A trap while one is handled saves them on the
stack in use.

The stack pointer only moves between stacks while the SoC's monitor of it is
off: a trap stops it first, the handler starts it with the limit of the stack for
interrupts, and the return stops it again, moves back to the thread's stack and
starts it with that stack's limit. Otherwise, a stack for interrupts below the
thread's would look like an overflow as the stack pointer moves.

With `clic`, `mtvec` points to one vector, to which all traps go. Otherwise it
points to 32 vectors, which all lead to the same code. Exceptions are reported as
faults, with the cause and the registers. Interrupts go to `__devkit_interrupt`.

An interrupt that preempts a handler saves the registers below it, on the stack
for interrupts, and returns to it with interrupts on. Threads switch only as the
outermost trap returns.

A switch copies the saved registers to the thread's stack, below its stack
pointer, gives that to the kernel's `switch`, and copies those of the next
thread back. That takes 128 bytes of the thread's stack, or 144 with an FPU,
which the arch checks for first. Traps return with `mret` in machine mode, with
interrupts on.

The vectors and the code of traps are in the `kernel` group, so that they run
from RAM by default.

## FPU

With the F extension, handlers run with the FPU off (`mstatus.FS` is Off), so a
handler that uses it faults. A thread's state of the FPU comes back when the trap
returns.

`init_context` keeps the end of each thread's stack for its FPU registers, 144
bytes. A switch saves them there only if the thread changed them (`FS` is Dirty),
and restores those of the next thread if it ever used the FPU (`FS` is Clean). A
thread that never used it costs nothing. The main thread keeps them in a static,
and the idle loops have none, as they do not use the FPU.

Without it, `float.rs` has the arithmetic, the comparisons and the conversions of
`f32` that the compiler calls, but `%` and conversions to integers of 64 bits.
They are in the [code group](../../../docs/code-placement.md) `float`, and most are
in assembly. They are faster than those of `compiler_builtins`, with the same
results ([math](../../../docs/math.md#measurements)), and weak symbols, which a SoC
can replace.

## Extra registers

With `riscv.extra_registers`, threads also keep registers that the ISA does not
have, such as those of a vector unit, in the same way as those of the FPU: off in
handlers, and saved only for threads that changed them, in 224 more bytes at the
end of each stack. The SoC's crate defines, with the C ABI and in the `kernel`
group:

| | |
|---|---|
| `__devkit_extra_off() -> usize` | turns the registers off, so that using them faults, and returns the state they had: 0 Off, 1 Initial, 2 Clean or 3 Dirty, as `mstatus.FS` |
| `__devkit_extra_on(state)` | sets that state |
| `__devkit_extra_save(area)`, `__devkit_extra_restore(area)` | write them to 224 bytes aligned to 16, and read them back; called with them off, and leave them off |

## Harts

`thread` keeps its state for up to 8 harts, by `mhartid`. A hart that has just
started runs on its stack for interrupts until `leave_interrupt_stack`, which
moves to the stack of its first thread and only then sets that stack's limit.

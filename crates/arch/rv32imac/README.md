# arch-rv32imac

What all SoCs with RV32IMAC cores have in common, in machine mode. It uses the
upstream target `riscv32imac-unknown-none-elf`, which has atomics.

| | |
|---|---|
| `lib.rs` | `Reset` |
| `interrupt` | `mstatus.MIE` |
| `thread` | traps, switching threads, and reporting faults |
| `link.x` | the layout of sections, with `memory.x` and `code.x` [of the target](../../../docs/configuration.md#from-settings-to-code) |

## What the SoC's crate defines

| | |
|---|---|
| `__devkit_interrupt(irq)` | handles CPU interrupt `irq` |
| `__devkit_stack_limit(limit)` | from now on, makes the stack pointer going below `limit` interrupt |

It calls `thread::init` when the kernel starts, and the rest of `thread` to
implement [`Platform`](../../core/README.md#platform). The interrupt controller is
the SoC's: it has to make an interrupt for a switch whenever
`thread::request_switch` is called outside of a trap.

## Start

`Reset` turns interrupts off, sets the stack pointer, puts the end of the stack
for interrupts into `mscratch`, clears `.bss`, copies `.data` and the
[code for RAM](../../../docs/code-placement.md), and calls `__devkit_start`. It is
in assembly, as Rust code may access memory that is not initialized yet.

The stacks are at the end of RAM: first the one of `main`, then the one for
interrupts. The heap is what is left between them and `.bss`. The linker fails if
that is less than the smallest heap.

## Traps

`mtvec` points to 32 vectors, which all lead to the same code. While a thread
runs, `mscratch` holds the end of the stack for interrupts; in a trap, it is 0.
A trap swaps it with the stack pointer, so that all registers and `mepc` are saved
on the stack for interrupts, never on the thread's. A trap while `mscratch` is 0
is a fault in a handler, which saves them on the stack in use.

Exceptions, and traps in handlers, are reported as faults, with the cause and the
registers. Interrupts go to `__devkit_interrupt`. Before that, the stack limit is
set to the stack for interrupts, and before returning, to the thread's again.

A switch copies the saved registers to the thread's stack, below its stack
pointer, gives that to the kernel's `switch`, and copies those of the next
thread back. That takes 128 bytes of the thread's stack, which the arch checks for
first. Traps return with `mret` in machine mode, with interrupts on.

The vectors and the code of traps are in the `kernel` group, so that they run
from RAM by default.

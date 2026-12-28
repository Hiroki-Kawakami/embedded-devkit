# arch_armv6m

What all SoCs with ARMv6-M cores have in common. It needs the MPU and VTOR,
which are optional in ARMv6-M, and up to 32 interrupts.

| | |
|---|---|
| `lib.rs` | the vector table and `Reset` |
| `interrupt` | PRIMASK and the NVIC |
| `thread` | switching threads, guarding stacks and reporting faults |
| `atomic.rs`, `builtins.rs`, `float.rs` | functions that the compiler calls |
| `link.x` | the layout of sections, with `memory.x` and `code.x` [of the target](../../../docs/configuration.md#generated-files) |
| `thumbv6m-devkit-none-eabi.json` | the [custom target](../../../docs/toolchain.md) |

## What the SoC's crate defines

| | |
|---|---|
| `__devkit_interrupt(irq)` | handles an interrupt |
| `__devkit_atomic_lock()`, `__devkit_atomic_unlock()` | a lock between cores, for atomics |

It also calls `thread::init` on each core, and the rest of `thread` to implement
[`Platform`](../../devkit/README.md#platform).

## Start

`Reset` sets the stack pointer and VTOR, as a debugger or the previous stage may
not have. It clears `.bss`, copies `.data` and the
[code for RAM](../../../docs/code-placement.md), and calls `__devkit_start`. It is
in assembly, as Rust code may access memory that is not initialized yet.

The stacks are at the end of RAM: first the one of `main`, then the one for
interrupts of the first core. The heap is what is left between them and `.bss`.
The linker fails if that is less than the smallest heap.

## Interrupts

All 32 vectors are the same function, which passes the number on to the SoC's
crate. The vector table is with the code, so in flash for targets that run from
there. Reading it is not affected by code placement.

Priorities are the bytes of the NVIC, of which it implements only the high bits;
the SoC's crate knows how many. Lower values are higher. PendSV has the lowest. NMI,
SVCall and SysTick are not used, and stop the core in a loop.

## Switching threads

Threads run on PSP, and everything that handles interrupts on MSP. PendSV saves
R4 to R11 on the thread's stack, where the hardware saved the other registers.
It calls `platform::switch` with the stack pointer, which returns that of the
next thread.

PendSV and HardFault call the kernel through pointers that `thread::init` sets.
Programs without the kernel, such as bootloaders, therefore do not contain it.
Until they are set, HardFault just loops.

## Guards and faults

The MPU guards the first 32 bytes of the current thread's stack (region 0) and
of the stack for interrupts (region 1). Each is one of the eight subregions of a
256-byte region, as the smallest region is larger than the guard. All other
memory is accessible as without the MPU.

HardFault finds out which stack was in use, and reports the registers that the
hardware saved there, and R4 to R11. If the guard kept it from saving them, only
the stack pointer and R4 to R11 are reported. The MPU does not apply to HardFault and NMI, so the report
itself can use the guarded bytes of the stack for interrupts. If that stack
overflowed further, nothing may be shown.

## Atomics

ARMv6-M has no instructions for atomic changes. The custom target makes the
compiler call functions for all atomics, which are here for 1, 2 and 4 bytes.
There are none for 8 bytes.

Loads are a single instruction and a barrier. Everything else runs with
interrupts off and under the SoC's lock. Stores do as well, as another core
could otherwise overwrite one between its load and its store. The lock is not
that of critical sections, because atomics are used in those.

These functions must not use atomics themselves.

`builtins.rs` replaces `__clzsi2`, which counts leading zeros. The kernel uses it
to choose threads, but the version of `compiler_builtins` cannot be placed in
RAM.

## Floating point

`float.rs` has the arithmetic, the comparisons and the conversions of `f32` that the
compiler calls, but division and `%`. Most are in assembly. They are faster than
those of `compiler_builtins`, with the same results
([math](../../../docs/math.md#measurements)).

Additions, subtractions and multiplications are in the
[code group](../../../docs/code-placement.md) `float`. The others are with the rest
of the code, as they are so short that a call to other memory takes longer than
what they gain there.

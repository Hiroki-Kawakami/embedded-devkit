# arch_armv8m

What all SoCs with ARMv8-M Mainline cores with the FPU have in common, running in
the Secure state. It uses the standard target `thumbv8m.main-none-eabihf`, whose
atomics are instructions, and supports up to 480 interrupts.

| | |
|---|---|
| `lib.rs` | the vector table, `Reset` and `StartCore` |
| `interrupt` | PRIMASK and the NVIC |
| `thread` | switching threads, guarding stacks and reporting faults |
| `link.x` | the layout of sections, with `memory.x` and `code.x` [of the target](../../../docs/configuration.md#generated-files) |

## What the SoC's crate defines

| | |
|---|---|
| its interrupt vectors | with `interrupts!(count)` |
| `__devkit_interrupt(irq)` | handles an interrupt |
| `__devkit_start_secondary()` | what a core other than the first runs, if there is one |

It also calls `thread::init` on each core, and the rest of `thread` to implement
[`Platform`](../../devkit/README.md#platform).

## Start

`Reset` clears MSPLIM, sets the stack pointer and VTOR, as a debugger or the
previous stage may not have, and enables the FPU. It clears `.bss`, copies
`.data` and the [code for RAM](../../../docs/code-placement.md), and calls
`__devkit_start`. It is in assembly, as Rust code may access memory that is not
initialized yet, and use the FPU.

Other cores start at `StartCore` (`start_core_entry()`), with their stack and
vector table set by whatever starts them. It enables their FPU, which each core
has its own switch of, and calls `__devkit_start_secondary`.

The stacks are at the end of RAM: first the one of `main`, then the one for
interrupts of the first core. The heap is what is left between them and `.bss`.
The linker fails if that is less than the smallest heap.

## Interrupts

All vectors of the SoC are the same function, which passes the number on to its
crate. The vector table is with the code, so in flash for targets that run from
there, at the first 512-byte boundary of the code's memory: after an image's
header, that leaves a gap. `interrupt::move_vectors_to_ram` makes a core use a copy, which has to be
aligned to 512 bytes; the linker fails if the table is larger than that.

Priorities are the bytes of the NVIC, of which it implements only the high bits;
the SoC's crate knows how many. Lower values are higher. PendSV has the lowest. MemManage, BusFault, UsageFault and SecureFault go to HardFault. NMI,
SVCall, DebugMonitor and SysTick are not used, and stop the core in a loop.

## Switching threads

Threads run on PSP, and everything that handles interrupts on MSP. PendSV saves
R4 to R11 and EXC_RETURN on the thread's stack, where the hardware saved the
other registers, and S16 to S31 if the thread used the FPU. The hardware saves
S0 to S15 lazily, only once the handler uses the FPU. PendSV calls
`platform::switch` with the stack pointer, which returns that of the next
thread.

PendSV and HardFault call the kernel through pointers that `thread::init` sets.
Programs without the kernel, such as bootloaders, therefore do not contain it.
Until they are set, HardFault just loops.

## Guards and faults

PSPLIM guards the first 32 bytes of the current thread's stack, and MSPLIM those
of the stack for interrupts. Going below one faults before the access. HardFault
and NMI ignore the limits, so the report itself can use the guarded bytes.

The limits only check SP, not the registers that PendSV stores below it. PSPLIM
is therefore above the guard by as much as PendSV stores, 104 bytes. A thread
needs that room at every switch anyway; the limit only reports the overflow when
SP gets there, instead of letting PendSV write below the guard.

HardFault finds out which stack was in use, and reports the registers that the
hardware saved there, with CFSR and R4 to R11. If a limit kept it from saving them,
it reports the overflow, the stack's limit and R4 to R11 instead.

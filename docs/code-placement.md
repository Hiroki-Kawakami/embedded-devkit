# Code placement

With `xip`, code that is not in the cache has to be read from flash, which makes
it many times slower. How much is in the cache depends on what else runs, on all
cores, and on where the linker puts each function. Functions that are used all
the time, or whose delay matters, can be copied to RAM at startup instead.

## Groups

`#[code(<group>)]` only says what a function is part of. The settings decide
where each group goes, so common code and drivers need not know the memories of
a SoC:

| place | |
|---|---|
| `normal` | with the rest of the code |
| `ram` | in the RAM that `code_memory` of the SoC names, which all cores can run code from |
| others | in other memories that `code_memory` names, such as one that is tightly coupled to the cores, which the SoC's README tells about |

`code_memory` is a [field of the target](configuration.md#the-target), and `code`
one of its [application](configuration.md#programs). The SoC sets the defaults,
which the board, the app and the target can override:

```nickel
# the SoC's devkit.ncl
code_memory = { ram = "sram", tcm = "tcm" },
programs.app.code = { kernel = "ram", uart_isr = "normal" },
```

```nickel
# the app's devkit.ncl
targets = {
  pico = { board = "raspberrypi_pico", programs.app.code = { uart_isr = "ram", my_isr = "ram" } },
},
```

A group that is not set anywhere is `normal`. With `lrun`, everything is in RAM,
and nothing is copied to `ram`; other places are still copied to. If there is
not enough room, linking fails.

| group | functions |
|---|---|
| `kernel` | scheduling, switching, waiting, notifying, critical sections, time, alarms, atomics, the entry of interrupts, and what wakes threads and futures: `unpark`, `Semaphore::give`, `Signal::signal`, the wake-ups of channels, and executors' wakers up to queuing a task |
| others | those of drivers, in the README of their SoC |

Polling tasks and futures is not part of `kernel`. Nor are the wakers of other
executors, and what channels do besides waking, such as moving values.

Applications can add functions to these groups or to their own:

```rust
#[devkit::code(my_isr)]
unsafe fn handler(_: *mut ()) { ... }
```

Names consist of lowercase words and digits with `_` in between, in Rust and in
the settings alike; section names have `-` instead. As applications have their
own groups, a misspelled name in the settings is not an error, and has no
effect.

`#[code(ram)]` is always in RAM, and has no setting. It is for what has to run
while the flash cannot be read, as while it is written: handlers of interrupts
at the top priority, and the code that writes it.

## What is moved

Only the function itself and what the compiler inlines into it.

- **Functions that it calls** stay where they are, unless they have `#[code]`,
  too. `#[code]` functions are never inlined: they would end up wherever their
  caller is. Small helpers are better inlined with `#[inline(always)]`. Marking
  one that the compiler used to inline costs a call each time, so it can make
  even code in RAM slower.
- **Closures** cannot have it. What takes them, such as `critical` and
  `Spinlock::with`, is `#[inline(always)]`, so that they become part of the
  function that has it. This includes closures in function pointer tables, such
  as those of `RawWakerVTable`: give them a name instead.
- **`async fn`** is rejected, as it would only apply to making the future, not to
  its body. Put it on functions that the body calls.
- **Functions of the compiler**, such as `memcpy` or `__clzsi2`, cannot have it.
  They have names that the ABI defines, so an arch or a SoC can replace them with
  its own, which can. Copying a value that is not aligned is enough for a call to
  `__aeabi_memcpy`. Returning a tuple from a critical section can cause that;
  writing to a variable outside the closure avoids it.
- **Constants**, such as `static` tables, stay in flash.

Without optimization, even the smallest helper is a function of its own, so
little is gained in debug builds.

A call between flash and RAM is too far for a direct one. The linker adds code
to bridge the distance, which makes these calls slower.

Code in RAM is not safe to run while the flash cannot be read by itself. All
that it calls and reads has to be in RAM, too: constants, the tables of
`match`, panic messages and the functions it calls. The SoCs keep the vector
table and the entry of interrupts in RAM for this. Debug builds call helpers even
for volatile accesses and atomics, so no handler runs then while the flash is
written.

## How it works

1. The macro gives each function a section of its own:
   `.code.<group>.<function>.<hash of the file>.<line>`. The linker removes unused
   code by section. With the same name for all, those in an object file would
   only be removed together, and unused ones would also keep what they call. The
   name is only set for targets without an operating system, as hosts may have
   other rules for it.
2. The CLI writes `code.x`, with a pattern such as `*(.code.kernel.*)` for each
   group in RAM, `ram` among them. It is empty for `lrun` and for programs of
   `layout.ram`, such as bootloaders, which are in RAM anyway. For the other
   places, `places.x` has an output section each, `.<place>_code`, with the
   patterns of its groups.
3. The arch's `link.x` puts these into `.ram_code` and the other sections,
   stored with the code. The rule for `.text` comes after them and takes the
   other `.code.*` sections.
4. `Reset` copies them from where they are stored.

The settings never reach the macro, so changing them does not compile
`devkit` again, and always takes effect
([configuration](configuration.md#generated-files)).

Functions are marked where they are defined, as C does with attributes, rather
than listed by name in a linker script. That would need mangled names, which
change, and would have to be repeated for each driver.

## Checking

After changing marked functions, check in a release build that what usually runs
does not call code in flash. Do so for each number of cores, and with the
settings that change the kernel, as inlining may differ.

1. Disassemble `.ram_code` (`objdump -d --section=.ram_code`) and look for calls
   out of it. The linker names the code that bridges the distance after where it
   leads, as in `__Thumbv6MABSLongThunk_<function>`. It may itself be in
   `.ram_code`, so look at what comes after the prefix.
2. Look at the calls through registers, such as those of `Waker`s, and at what
   their tables contain.

Code for panics, for the end of threads and for interrupts without a handler may
be in flash.

Compare the speed with `lrun`, too, where placement makes no difference. If it is
slower than before, too much is no longer inlined. Measurements with `xip` need
several layouts, as the time of the same code can differ by more than a factor of
two between them. The linker makes them with `--shuffle-sections=.text*=<seed>`
and `--shuffle-sections=.code*=<seed>`. Moving all of the code by the same
distance is not enough, as most functions would stay where they are relative to
each other. Also keep the rest of the program the same.

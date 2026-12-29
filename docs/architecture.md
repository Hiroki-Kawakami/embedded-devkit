# Architecture

## Layers

| layer | crates | has |
|---|---|---|
| common | `devkit`, `devkit_macros` | what does not depend on the hardware, logging, the devices of a board, and the start of an application |
| arch | `crates/arch/*` | the CPU: startup, linker script, interrupts, thread switching |
| driver | `crates/driver/*` | peripherals that several SoCs share, and the devices around the chip |
| SoC | `crates/soc/*` | the chip: registers, clocks, peripherals, memories, runners, bootloader |
| board | `crates/board/*` | what is around the chip: its flash, crystal, console and devices |
| library | `crates/lib/*` | one function each, such as a network stack or rendering, for the crates and applications that choose to use it |

A crate depends only on those to its left:

```
devkit_macros <- devkit <- arch_*, driver_* <- soc_* <- board_* <- application
```

The drivers of devices, in `crates/driver/device/`, `crates/driver/generic/` and
`crates/driver/sim/`, may also use `soc`, for a device that is part of some SoCs
or what works better on one; such a driver is between `soc_*` and `board_*`, and
works only with the SoCs it is written for. Those of shared IPs, in
`crates/driver/ip/`, stay to the left of `soc_*`.
Within the arch and SoC layers, the crate of a family, as `arch_riscv` or `soc_esp`, is to
the left of those of its members.

The libraries have no common place in this order: each is to the right of what
it depends on, and boards may use some of them. `media_engine` uses `soc` as
drivers of devices do: it gives the accelerators of different SoCs one API, and
has a module for each SoC that drives them through the SoC's crate.
`devkit_boot` depends on nothing; a SoC's bootloader is a separate program that
depends on it, on `devkit` and on the target's SoC and board.

A board is made for one SoC, so its crate uses that SoC's crate directly. Crates
that work with any target, and applications, use the target's crates as `arch`,
`soc` and `board`, which [the CLI](configuration.md#fields) resolves to those of
the target: only they are built. What an application may or may not need is in
its own `dependencies`.

### Calls to lower layers

Common code needs some things that only the hardware layers can do. These are
bound when linking, so they work before anything is initialized and there is
no circular dependency:

| from | to | what |
|---|---|---|
| `devkit` | SoC | the `Platform` trait, which `devkit::platform!` implements as `__devkit_*` functions |
| arch | SoC | handling an interrupt (`__devkit_interrupt`), the lock of atomics if the arch needs one, and what the arch's README lists, such as the guard of stacks |
| arch | application | the entry point (`__devkit_start`), which `entry!` and `raw_entry!` define |

What the [console](console.md) sends, logs among it, uses nothing else of `devkit`
but the time, so that it works anywhere, also in interrupt handlers and on a
panic. The board registers where it goes at run time: first a function, then a
serial device.

## Rules

- **No concrete names in common crates.** They describe what hardware can do,
  and never name a chip, board or driver, not even as an example. What is
  specific to an implementation stays there, and its callers decide how to
  handle it. The host is the exception: `devkit` runs on it with a
  platform of its own, on which every crate is unit tested, rather than through
  an arch and a SoC.
- **Settings** ([configuration](configuration.md)) are declared by the crate
  they belong to, and set by the SoC, the board and the application. What the
  CLI uses is a field of the target instead. Crates turn settings into cfgs,
  which they and the crates that depend on them can branch on.
- **A crate of its own** needs one of these reasons: the dependencies would be
  circular otherwise; targets or applications differ in whether they use it,
  which includes separate programs; or it is meant to be replaced as a whole. A
  procedural macro has to be one, too.
- **Names.** Crates are named in `snake_case`. Those of the three layers are
  called after their layer, as in `soc_rp2040`. Others take the prefix `devkit_`
  only where the name would be too general without it.
- **Registers** have the same interface on all SoCs, that of
  `devkit::reg`: `RESETS.reset().modify(|w| w.set_uart0(true))`. The
  definitions are in `src/regs/` of the SoC's crate and cover all its
  peripherals, except those of shared IPs, which are in their driver. A SoC
  whose revisions differ has a directory in `src/regs/` for each, which its
  setting `revision` chooses. They are generated once from what the vendor
  publishes, and committed. Only facts are taken, the names, addresses, bit
  positions and access of the registers, so they are under the license of this
  project. The header of each file names the source. The generators are not
  kept. Registers of shared IPs are written by hand instead, as
  [shared IPs](#shared-ips) tells.
- **Clocks** are set up by the bootloader with the SoC's defaults, and
  `soc::init()` changes those that the settings want otherwise, comparing with
  the registers rather than assuming the defaults ([booting](boot.md)).
- **Drivers** use the hardware through [the HAL](../crates/devkit/README.md#hal),
  `devkit::hal`, rather than a SoC's crate. It has a trait for each
  capability that drivers need. What hardware cannot do within one, such as a
  speed, fails at run time. What only one SoC has is used through its concrete
  type.

## Shared IPs

A peripheral that several SoCs have, or one that a SoC vendor licenses from
its designer, is in the `driver_*` crate of the vendor that designs it, in
`crates/driver/ip/`, as `driver_espressif` or `driver_synopsys`, whichever
vendor makes the SoCs. It has its registers and controls it: setting it up, its FIFOs,
what its interrupt handler does, and its state. The SoC's crate has what is
specific to the chip: the address, claiming it, its pins, resets, clocks and
registering its interrupt, and what its vendor added around the IP. It gives
the driver what it needs as values, and its own types keep their API while the
driver does the work. A driver of another vendor's IP uses a feature of a SoC's
bus, such as aliases that set and clear bits, only under a setting that the SoC
chooses. Where SoCs have different versions of an IP, the driver has a module
for each, which the SoC chooses with a setting of the driver that it fixes. A
peripheral that a SoC vendor designs and only one of its SoCs has stays in that
SoC's crate until another has it.

The registers of shared IPs are written by hand with `reg_block!` and
`reg_fields!` of `devkit::reg`, from the public documents that describe
them, and only those that the driver uses; the header of each file names the
documents. Like the registers of a SoC, they take only facts, so they are under
the license of this project. The generated registers of a SoC leave out those
of licensed IPs, also of those that no driver uses yet.

## SoC families

What SoCs of a family share beyond their peripherals is in the crate of the
family, in `crates/soc/`, as `soc_esp` and `soc_rp2`: calls to the boot ROM, the
boot flash and the bootloader. Its crate takes what differs as values from the
SoC's crate, as a driver does. What their [runners](cli.md#adding-images-and-runners)
share is in `tools/devkit_cli/host`.

## Devices

What is around the chip, such as LEDs, buttons, displays and codecs, is reached
through [`devkit::device`](../crates/devkit/docs/device.md), whatever drives it. A
device's driver is a `driver_*` crate of its own, one for each chip or family of
chips, in `crates/driver/device/`, as `driver_pi4ioe`. Drivers that need no chip
of their own, as they only turn what the HAL gives into a device, are in
`crates/driver/generic/`, named after what they drive, as in `driver_gpio_led`.
Those of devices that only the [simulator](simulator.md#devices) has are in
`crates/driver/sim/`.
The board makes the drivers, with the pins and buses that the HAL gives, and
registers them.

## Ownership of hardware

Peripherals, pins and interrupts are claimed at run time with
`devkit::claim`. Taking one that is in use returns `InUse`, and dropping it
releases it. If taking several fails, those taken so far are released.

Output on a panic is an exception: as nothing else is meant to run any more, the
console polls its registers itself, and may take what it shares without the
lock if another core keeps it.

## Execution

Threads are what gets the CPU. They have priorities and run on all cores of the
kernel, up to two of the same kind. Executors run inside threads and have no
priorities of their own, nor do interrupts run any. Code that computes for long
or blocks has its own thread, and I/O usually runs as futures on a
`LocalExecutor` in one thread. See [threads](../crates/devkit/docs/thread.md) and
[the executor](../crates/devkit/docs/executor.md).

A critical section (`devkit::sync::critical`) turns interrupts off on its
core and excludes the critical sections of all cores: there is a single lock.
They have to be short. They do not block or allocate, and do nothing that takes
longer the more there is of something. The exceptions are the wait queues of
locks, semaphores and channels, which are sorted by priority: adding a waiter
takes longer the more there are that wait for the same thing.

## Start of an application

[Booting](boot.md) ends at the arch's `Reset`, which prepares the memory and
calls what `entry!` defines:

1. `soc::init_early()`: what has to come before any other code, such as making
   the code that `Reset` copied to RAM visible to the cores.
2. `board::init_early()`: the log goes to the console that the bootloader set
   up, which sends by polling.
3. `soc::init()`: locks, the clocks that the settings change, time, the heap and
   memories such as PSRAM.
4. The kernel starts. The caller becomes its first thread, and the other cores
   start. Interrupts get their own stacks.
5. The thread of the [device](../crates/devkit/docs/device.md) drivers starts,
   or it panics.
6. `board::init()`, an `async fn` that `block_on` runs to its end: the console
   as a serial device, and the other devices. From here on, all of the API can
   be used.
7. The application's `main`, in the first thread, with priority 5.

So the log, and the report of a panic or a fault, come out from the bootloader
on, through all of these steps.

`raw_entry!` skips all of this and calls its function with only the memory
prepared. Bootloaders use it, and contain no scheduler or executor. They call
the SoC's `init_bootloader()` and the board's `init_bootloader()` themselves,
for the clocks and the console.

## Adding to it

### A board

1. Add `crates/board/<name>` with a crate `board_<name>`, whose `devkit.ncl` is
   a `devkit.board`. The board usually [extends](configuration.md#layers) the
   generic board of its SoC, or another board, and its crate uses that one's: it
   re-exports `init_bootloader` and `init_early`, which set up the console, and
   its `init()` awaits that one's `init()` and then registers the board's own
   devices. Those that do not depend on each other are made with `join!`, so
   that one's waits for its hardware do not hold up the others.
2. If its serial port or debugger differ from the SoC's, set
   [`host`](configuration.md#the-host), with `host.console` if it does not
   extend a generic board. Add a `host.py` only for another way
   to [make images or run them](cli.md#adding-images-and-runners).

A board for the [simulator](simulator.md) that stands for a real one is a board of
its own, in the directory `sim` of the real one, as `board_m5stack_tab5_sim`.

### A SoC

1. Add `crates/soc/<name>` with a crate `soc_<name>`, whose `devkit.ncl` is a
   `devkit.soc` with the [fields of the target](configuration.md#the-target)
   that the chip decides. The crate implements `Platform` and
   `__devkit_interrupt`, and the functions that its arch takes from it.
2. Add `host.py`, with the functions that make its [images and run
   them](cli.md#adding-images-and-runners).
3. Add the bootloader as `crates/soc/<name>/boot`, a crate `soc_<name>_boot` of
   kind `bin` that implements `devkit_boot::Soc`, or use that of its family; the
   SoC's `programs.bootloader` names it, and its `layout` places it. The SoC's
   crate has `init_bootloader()`, which sets up the clocks with their defaults,
   and `init_early()`; a generic board, `crates/board/generic_<name>`, has the
   console. A SoC that needs no bootloader has no such program.
4. Add the SoC to `nix/platforms.nix`, with its archs and host tools, and host
   tools that are new to `hostTools` in `nix/lib.nix`.
5. Mark functions with the [groups](code-placement.md) its `programs.app.code`
   sets.

A SoC with several archs lists them in `archs`. A SoC uses the target's arch
as `arch`, which `devkit.soc` adds to its dependencies.

### An arch

1. Add `crates/arch/<name>` with a crate `arch_<name>`, whose `devkit.ncl` sets
   `triple` and `toolchain`, and its linker script in `rustc`. It has the
   linker script, which includes `memory.x` and `code.x`, and the startup code,
   which also copies the code for RAM. An arch of an ISA whose family has a
   common crate, as `arch_riscv`, only re-exports that and names the target.
   The linker script keeps `.debug_frame` or `.eh_frame` out of the memories but
   in the ELF file, for the [reports](console.md#reports) of panics and faults.
2. Add it to `nix/platforms.nix`.
3. If it uses the nightly and an upstream target, update the
   [pinned files](toolchain.md#updating-the-nightly), which are only those of
   the targets in use.

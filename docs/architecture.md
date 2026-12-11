# Architecture

## Layers

| layer | crates | has |
|---|---|---|
| common | `devkit-core`, `devkit-log`, `devkit-macros`, `devkit-boot` | what does not depend on the hardware, and the devices of a board |
| arch | `crates/arch/*` | the CPU: startup, linker script, interrupts, thread switching |
| driver | `crates/driver/*` | peripherals that several SoCs share, and the devices around the chip |
| SoC | `crates/soc/*` | the chip: registers, clocks, peripherals, memories, runners, bootloader |
| board | `crates/board/*` | what is around the chip: its flash, crystal, console and devices |
| facade | `devkit` | the crates of the target under one name, and their initialization |

A crate depends only on those to its left:

```
devkit-log, devkit-macros <- devkit-core <- arch-*, driver-* <- soc-* <- board-* <- devkit <- application
```

`board-*` also takes `devkit-log` directly, to register the console. Within the
arch and SoC layers, the crate of a family, as `arch-riscv` or `soc-esp`, is to
the left of those of its members. `devkit-boot` depends on nothing; a SoC's
bootloader is a separate program that depends on it and on `devkit`. Libraries that applications add depend on the crates they need
rather than on the facade.

A board is made for one SoC, so its crate uses that SoC's crate directly.

The facade selects the crates with dependencies that are conditional on
`devkit_arch`, `devkit_soc` and `devkit_board`. Only those of the target are
built. What an application may or may not need is not part of the facade; its
own `Cargo.toml` names it.

### Calls to lower layers

Common code needs some things that only the hardware layers can do. These are
bound when linking, so they work before anything is initialized and there is
no circular dependency:

| from | to | what |
|---|---|---|
| `devkit-core` | SoC | the `Platform` trait, which `devkit_core::platform!` implements as `__devkit_*` functions |
| arch | SoC | handling an interrupt (`__devkit_interrupt`), the lock of atomics if the arch needs one, and what the arch's README lists, such as the guard of stacks |
| arch | application | the entry point (`__devkit_start`), which `entry!` and `raw_entry!` define |

`devkit-log` depends on no other crate, so that any can log. The board registers
its output at run time.

## Rules

- **No concrete names in common crates.** They describe what hardware can do,
  and never name a chip, board or driver, not even as an example. What is
  specific to an implementation stays there, and its callers decide how to
  handle it. The host is the exception: `devkit-core` runs on it with a
  platform of its own, on which every crate is unit tested, rather than through
  an arch and a SoC.
- **Only archs, SoCs and boards have settings** ([configuration](configuration.md)).
  Other crates use cargo features. Every crate and application can branch on the
  resulting cfgs.
- **A crate of its own** needs one of these reasons: the dependencies would be
  circular otherwise; targets or applications differ in whether they use it,
  which includes separate programs; or it is meant to be replaced as a whole. A
  procedural macro has to be one, too.
- **Names.** Crates of the three layers are called after their layer, as in
  `soc-rp2040`. Others take the prefix `devkit-` only where the name would be
  too general without it.
- **Registers** have the same interface on all SoCs, that of
  `devkit_core::reg`: `RESETS.reset().modify(|w| w.set_uart0(true))`. The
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
- **Drivers** use the hardware through [the HAL](../crates/core/README.md#hal),
  `devkit_core::hal`, rather than a SoC's crate. It has a trait for each
  capability that drivers need. What hardware cannot do within one, such as a
  speed, fails at run time. What only one SoC has is used through its concrete
  type.

## Shared IPs

A peripheral that several SoCs have, or one that a SoC vendor licenses from
its designer, is in the `driver-*` crate of the vendor that designs it, in
`crates/driver/ip/`, as `driver-espressif` or `driver-synopsys`, whichever
vendor makes the SoCs. It has its registers and controls it: setting it up, its FIFOs,
what its interrupt handler does, and its state. The SoC's crate has what is
specific to the chip: the address, claiming it, its pins, resets, clocks and
registering its interrupt, and what its vendor added around the IP. It gives
the driver what it needs as values, and its own types keep their API while the
driver does the work. A driver of another vendor's IP uses a feature of a SoC's
bus, such as aliases that set and clear bits, only under a cargo feature that
the SoC chooses. Where SoCs have different versions of an IP,
the driver has a module for each, which the SoC chooses with a cargo feature. A
peripheral that a SoC vendor designs and only one of its SoCs has stays in that
SoC's crate until another has it.

The registers of shared IPs are written by hand with `reg_block!` and
`reg_fields!` of `devkit_core::reg`, from the public documents that describe
them, and only those that the driver uses; the header of each file names the
documents. Like the registers of a SoC, they take only facts, so they are under
the license of this project. The generated registers of a SoC leave out those
of licensed IPs, also of those that no driver uses yet.

## SoC families

What SoCs of a family share beyond their peripherals is in the crate of the
family, in `crates/soc/`, as `soc-esp` and `soc-rp2`: calls to the boot ROM, the boot flash,
the bootloader, and the host code of their runners, which their `soc.py` loads.
Its crate takes what differs as values from the SoC's crate, as a driver does.

## Devices

What is around the chip, such as LEDs, buttons, displays and codecs, is reached
through [`devkit_core::device`](../crates/core/docs/device.md), whatever drives it. A
device's driver is a `driver-*` crate of its own, one for each chip or family of
chips, in `crates/driver/device/`, as `driver-pi4ioe`. Drivers that need no chip
of their own, as they only turn what the HAL gives into a device, are in
`crates/driver/generic/`, named after what they drive, as in `driver-gpio-led`.
The board makes the drivers, with the pins and buses that the HAL gives, and
registers them.

## Ownership of hardware

Peripherals, pins and interrupts are claimed at run time with
`devkit_core::claim`. Taking one that is in use returns `InUse`, and dropping it
releases it. If taking several fails, those taken so far are released.

Output on a panic is an exception: as nothing else is meant to run any more, the
console polls its registers itself, and may take what it shares without the
lock if another core keeps it.

## Execution

Threads are what gets the CPU. They have priorities and run on all cores of the
kernel, up to two of the same kind. Executors run inside threads and have no
priorities of their own, nor do interrupts run any. Code that computes for long
or blocks has its own thread, and I/O usually runs as futures on a
`LocalExecutor` in one thread. See [threads](../crates/core/docs/thread.md) and
[the executor](../crates/core/docs/executor.md).

A critical section (`devkit_core::sync::critical`) turns interrupts off on its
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
5. The thread of the [device](../crates/core/docs/device.md) drivers starts,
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

1. Add `crates/board/<name>` with a `board.toml` and a crate `board-<name>`.
   The board usually [extends](configuration.md#boardtoml) the generic board of
   its SoC, or another board, and its crate uses that one's: it re-exports
   `init_bootloader` and `init_early`, which set up the console, and its `init()`
   awaits that one's `init()` and then registers the board's own devices. Those
   that do not depend on each other are made with `join!`, so that one's waits
   for its hardware do not hold up the others.
2. Add the dependency to `crates/devkit/Cargo.toml` and the re-export to its
   `lib.rs`, both conditional on `devkit_board`.
3. Update the [lock files](../README.md#lock-files).

### A SoC

1. Add `crates/soc/<name>` with a `soc.toml` and a crate `soc-<name>`. The crate
   implements `Platform` and `__devkit_interrupt`, and the functions that its
   arch takes from it. Its `build.rs` copies the
   [generated files](configuration.md#from-settings-to-code) to `OUT_DIR`.
2. Add `soc.py`, with a class of [runners](cli.md#adding-runners).
3. Add the bootloader as `crates/soc/<name>/boot`, a crate `soc-<name>-boot`
   that implements `devkit_boot::Soc`, or use that of its family, which the
   class in `soc.py` names with `BOOTLOADER`. The SoC's crate has
   `init_bootloader()`, which sets up the clocks with their defaults, and
   `init_early()`; a generic board, `crates/board/generic_<name>`, has the
   console.
4. Add host tools that are new to `hostTools` in `nix/lib.nix`.
5. Add it to the facade as for a board, with `devkit_soc`.
6. Mark functions with the [groups](code-placement.md) its `soc.toml` sets.

A SoC with several archs lists them in the values of its setting `arch`, and
depends on each arch's crate under `cfg(devkit_arch = "...")`.

### An arch

1. Add `crates/arch/<name>` with an `arch.toml` and a crate `arch-<name>`. It
   has the linker script, which includes `memory.x` and `code.x`, and the
   startup code, which also copies the code for RAM. An arch of an ISA whose
   family has a common crate, as `arch-riscv`, only re-exports that and names
   the target.
2. If it uses the nightly and an upstream target, update the
   [pinned files](toolchain.md#updating-the-nightly), which are only those of
   the targets in use.
3. Add it to the facade as for a board, with `devkit_arch`.

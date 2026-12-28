# Configuration

Every crate, and every application, has a `devkit.ncl` in its directory: a
[Nickel](https://nickel-lang.org) function that takes `devkit` and returns the
crate's layer. The CLI evaluates those of a build together, in one evaluation
that is the same for the application and its bootloader.

```nickel
fun devkit => devkit.soc {
  name = "soc_rp2040",
  dependencies = ["driver_raspberrypi", "soc_rp2"],
  memory = {
    sram = { origin = 0x20000000, length = 0x42000 },
    flash = { origin = 0x10000000, xip = true },
  },
  options.soc = {
    flash_type = devkit.choice ["generic", "w25q"] { default = "generic" },
    xosc_hz = devkit.int { range = [1000000, 15000000] },
  },
  config.raspberrypi.gpio = devkit.fixed "v0",
  rustc.cfg.rp2040_flash_type = devkit.options.soc.flash_type,
}
```

## Layers

`devkit.crate`, `devkit.soc`, `devkit.board`, `devkit.project` and `devkit.app`
make the layer of a file. They differ in their priority, and in the dependencies
they add:

| | priority | added dependencies |
|---|---|---|
| `devkit.crate` | -300 | |
| `devkit.soc` | -200 | `devkit` and `arch` |
| `devkit.board` | -100, plus one for each board it is based on | `devkit`, `soc` and the board it `extends` |
| `devkit.project` | 0 | |
| `devkit.app` | 50, or 0 if it is the project itself | `devkit`, `soc` and `board` |
| an entry of the project's `targets` | 100 | |

An app that has `targets` is a [project](cli.md#projects-and-targets) itself. A
`devkit.project` is no crate: it has the targets of apps that are, and what it
sets is for all of them.

All layers of the crates that a build has are merged, those of a lower priority
first:

- a record takes the fields of the next layer, field by field;
- a list is followed by that of the next layer, unless that one is
  `devkit.replace [...]`;
- anything else is replaced.

Layers of the same priority are merged in the same way, except that a value
other than a record or a list that two of them set has to be the same.

A value of `devkit.fixed` can be changed by layers of a negative priority, and
stays fixed: an application, or a target, that sets another value is an error. A
SoC fixes what the chip decides, such as the generation of a driver's
registers.

Values may depend on others, of any layer: `devkit.config`, `devkit.options`
and `devkit.target` are those of the whole build, after the merge.

## Fields

| field | |
|---|---|
| `name` | the crate's name, in `snake_case`, by which the CLI finds it |
| `kind` | `lib` (default), `bin` (default for apps), for a [program](#programs), or `proc-macro` |
| `dependencies` | the crates it uses; `arch`, `soc` and `board` are the target's, under those names |
| `extends` | of a board: the board it is based on, by the name after `board_` |
| `options` | its settings, by namespace |
| `config` | values of settings, by namespace |
| `resources` | the definition of its [fonts and images](resources.md) |
| `rustc` | how rustc builds it |
| `targets`, `default_target` | of a project: its targets, by name |
| `external_crates` | of a project: directories with [more crates](#the-crates-of-a-project) |
| `test_targets` | the targets of its tests, by name |
| anything else | a field of the target |

A target's name, and that of a setting, is in `snake_case`. A crate's `options`,
`resources`, `rustc` and `dependencies` are its own; those in an entry of
`targets` or `test_targets` belong to the crate that has it. A `devkit.project`
and its targets have none of these, and it has no `name`, `kind` or
`test_targets`.

### The crates of a project

Besides those of embedded-devkit, a project can use the crates under its
directories `apps` and `crates`, and those outside of it in the directories that
`external_crates` names:

```nickel
external_crates = ["../shared/crates", "../some_driver"],
```

Paths are relative to the `devkit.ncl` of the project. Each directory with a
`devkit.ncl`, at any depth, is a crate, unless it is a `devkit.project`. All of
them need names of their own, and only those that a build depends on are built.

A board of the project's own is one of them, for hardware that nobody else has:
`crates/my_board` with a crate `board_my_board`, whose `devkit.ncl` is a
`devkit.board`, as [those of embedded-devkit](architecture.md#a-board). Targets
select it with `board = "my_board"`.

## Settings

A crate declares its settings in `options`, each as `<namespace>.<setting>`,
with a default or without:

```nickel
options.soc = {
  sys_clock_hz = devkit.int { range = [48000000, 133000000], default = 125000000 },
  flash_type = devkit.choice ["generic", "w25q"] { default = "generic" },
  xosc_hz = devkit.int { range = [1000000, 15000000] },
},
```

The crate chooses the namespace: SoCs use `soc`, boards `board`, and other
crates the word that starts their cfgs, their name without its layer:
`raspberrypi`, `riscv`, `devkit`. Two crates of a build cannot declare the same setting, but
crates that are never in the same build can, so that a setting of the target's
SoC or board has the same name for every target.

The default is the crate's value, at the priority of its layer. Others set it in
`config`, by the same name:

```nickel
config.soc = {
  flash_type = "w25q",
  xosc_hz = 12000000,
},
```

After the merge, each setting of the build has a value, of what its declaration
allows. A setting without a default has to be set by another layer, and setting
one that no crate of the build declares is an error. The README of each crate
lists its settings.

`devkit.config.<namespace>.<setting>` is the value, and
`devkit.options.<namespace>.<setting>` the declaration with its value.

Nickel's records are recursive: inside `options = { devkit.x = ... }`, `devkit`
is that field, not the library. Such a namespace is declared with the full path,
`options.devkit.x = devkit.bool { ... }`. For the same reason, `{ value = value }`
refers to itself. `default` and `priority` are keywords of Nickel, and cannot
name arguments or bindings.

### Threads

A crate that starts a thread of its own declares it as a setting, with the
defaults:

```nickel
options.net.thread = devkit.thread { stack_size = 8192, priority = 5 },
```

| field | |
|---|---|
| `stack_size` | in bytes, from 1024 to 1048576 |
| `priority` | from 0 to 31; higher ones run first |
| `core` | the only core to run on, or `"any"`, the default |

Others set only what differs, as `config.net.thread.priority = 8`. The functions
that start threads for the application, such as those that decode an image, take
the same as arguments instead.

## The target

The fields of the target are those that the CLI uses. The SoC, its board and the
application set them like settings, in the same order.

| field | |
|---|---|
| `soc`, `board`, `arch` | the target's crates, by the name after `soc_`, `board_` and `arch_`; the board sets `soc`, a target `board` |
| `archs` | of the SoC: the archs it can be built for |
| `triple`, `custom_target` | of the arch: the Rust target, and whether its definition is in the [toolchain](toolchain.md) rather than upstream |
| `toolchain` | of the arch: which toolchain builds it |
| `unwind_tables` | of the arch: whether functions that do not return have to be told to save their return address, for the [calls](console.md#reports) that led to a panic (optional) |
| `memory` | the memories |
| `boot_modes`, `boot_mode` | the [boot modes](boot.md#boot-modes), and the one to build for |
| `programs` | the [programs](#programs) that it consists of, by their names |
| `layout` | [where they are](#layout), and the partition table |
| `partition_align` | the [alignment of partitions](partitions.md#in-devkitncl), by their type |
| `partitions` | the [partitions](partitions.md) (optional) |
| `code_memory` | the memories that [groups of code](code-placement.md) can go to |
| `max_cores`, `cores` | the cores of the SoC, and those to run on |
| `has` | what it is capable of, as values of the `devkit_has` cfg (optional) |
| `runner` | the [runner](cli.md#runners) to use instead of the SoC's default (optional) |
| `host` | [how the host reaches the board](#the-host) |

A memory has an `origin` and a `length` in bytes. `xip = true` is for those that
code is stored in and runs from in place. They cannot be used for data, or for
code that is copied. A SoC leaves out what depends on the board, such as the
length of the flash, and the board completes it. A boot mode names the memories
for code and for data:

```nickel
boot_modes = {
  xip = { code = "flash", data = "sram" },
  lrun = { code = "sram", data = "sram", load = ["bootloader", "app"] },
},
```

What else it has is up to the [runners](cli.md#adding-images-and-runners), as
[`load`](boot.md#boot-modes) of those of the SoCs so far.

A board or a project can add memories, and boot modes that use them. If a memory
has to be initialized first, the crate of the layer that defines it does that.

### Programs

A target consists of programs, which one build makes together. Every target has
`app`, the application. The SoC, its board, the app or a target can add others,
such as the bootloader, [further applications](partitions.md#several-programs) or
programs for other cores:

```nickel
programs = {
  bootloader = { crate = "soc_rp2_boot", profile = "release" },
  app = {
    main_stack_size = 8192,
    interrupt_stack_size = 2048,
    code = { kernel = "ram", uart_isr = "normal" },
  },
},
```

| field | |
|---|---|
| `crate` | a crate of kind `bin`, of which no other program is. For `app`, it is that of the project unless set; a `devkit.project` has none |

| field of those without a place in [`layout.ram`](#layout) | |
|---|---|
| `main_stack_size`, `interrupt_stack_size` | in bytes |
| `code` | [where groups of code go](code-placement.md) |

What others leave out of these is as `app` has it, each group of `code` on its
own.

| field of those besides `app` | |
|---|---|
| `profile` | `release` or `debug`, to always build it so (optional) |
| `arch` | that of the core it runs on, if it is another than the target's. It need not be one of `archs` (optional) |
| `config` | settings over those of the target, also over `devkit.fixed` ones (optional) |

Programs without `arch` and `config` share the settings of the target, and the
crates that are built with them. The others are evaluated and built on their own.
Each program is stored in one [partition](partitions.md) or in `layout.flash`, in
the format of the type there.

A project with several applications has a `devkit.project`, whose targets name
the one to use, and each application in a directory of its own under `apps`:

```nickel
# devkit.ncl
fun devkit => devkit.project {
  default_target = "main",
  targets = {
    main = { board = "raspberrypi_pico2", programs.app.crate = "product_main" },
    factory_test = { board = "raspberrypi_pico2", programs.app.crate = "product_factory_test" },
  },
}
```

```nickel
# apps/main/devkit.ncl
fun devkit => devkit.app {
  name = "product_main",
  programs.app.main_stack_size = 16384,
}
```

What an application sets is over what the project does, and applies to each
target that uses it.

### Layout

```nickel
layout = {
  flash = {
    bootloader = { offset = 0x0, length = 0x3000 },
    partition_table = { offset = 0x3000 },
  },
  ram.bootloader = { memory = "sram", offset = 0x3c000, length = 0x6000 },
},
```

| field | |
|---|---|
| `flash` | where the [partition table](partitions.md), which has 4 KB, and programs that are in no partition are stored. They must not overlap. The partitions come after them. The `type` of a program says which [`<type>_image`](cli.md#adding-images-and-runners) makes what is stored; without it, that is the name of the program |
| `ram` | the memory that a program is linked to and uses, for code, data and its stack. It has no heap. All in `flash` need it. Programs that are not here use the memories of the boot mode, all of them, as `app` always does |

Programs that run at the same time need RAM of their own. A target takes it from
the memory of the others, and moves what is at its end, such as the bootloader:

```nickel
programs.radio = { crate = "product_radio" },
memory = {
  sram.length = 0x7e000,
  radio_ram = { origin = 0x2007e000, length = 0x4000 },
},
layout.ram = {
  radio = { memory = "radio_ram", offset = 0x0, length = 0x4000 },
  bootloader.offset = 0x78000,
},
```

### The host

| field of `host` | |
|---|---|
| `console` | where the host finds the [console](console.md): `usb`, a serial port at the board's USB connector; `uart`, pins that an adapter is connected to; `none`; or `socket`, of the simulator |
| `usb_id` | the USB ID of the serial port at the connector, as `"<vendor>:<product>"`, or a list if it may be one of several (optional) |
| `debugger` | the adapter at the debug port: its `interface`, a file of OpenOCD's `interface/`, and the `speed` in kHz (optional) |

`config.board.console` of the generic boards is another thing: what of the chip
the program sends its console to. They set `host.console` from it, `uart` for
`uart0`. A board that has a converter between that UART and its USB connector
sets `usb`, and the converter's ID in place of the SoC's:

```nickel
config.board.console = "uart0",
host = {
  console = "usb",
  usb_id = "10c4:ea60",
},
```

A board or a target with another debugger only sets what differs, such as
`host.debugger.speed = 1000`.

## rustc

| field | |
|---|---|
| `cfg` | the cfgs of the crate |
| `opt_level` | its optimization, in release and debug builds alike |
| `codegen_units` | |
| `lto` | of a bin: link-time optimization, `true` for fat |
| `link_search`, `link_args` | where the linker looks, relative to the crate's directory, and what it gets, for programs that the crate is part of |

Each entry of `cfg` is one of:

| | cfg |
|---|---|
| a bool | `#[cfg(name)]` if it is true |
| a setting, `devkit.options.soc.flash_type` | `#[cfg(name = "w25q")]`, with the values that the setting allows |
| `{ value, values }` | `#[cfg(name = "value")]`, one of `values` |

A crate's cfgs are also those of the crates that depend on it, so that they can
branch on them too. Their names start with a word for the crate, without its
layer: `raspberrypi_gpio`, `rp2040_flash_type`, `devkit_sched_stats`. Two
crates of a build cannot have the same cfg.

Every crate has the cfgs of the target:

| cfg | |
|---|---|
| `devkit_arch`, `devkit_soc`, `devkit_board` | the target's crates: `#[cfg(devkit_soc = "rp2040")]` |
| `devkit_boot_mode`, `devkit_cores` | `#[cfg(devkit_boot_mode = "xip")]` |
| `devkit_has` | each value of `has` |

`--check-cfg` covers the names and values of all cfgs, those of the target with
all archs, SoCs and boards. Code for other targets causes no warnings, but
misspelled names and values do.

## Constants

The CLI generates the crate `devkit_config` for each build, which every crate
gets:

| | |
|---|---|
| `devkit_config::<namespace>::<SETTING>` | each setting of the build: `devkit_config::soc::XOSC_HZ` |
| `devkit_config::target` | `ARCH`, `SOC`, `BOARD`, `BOOT_MODE`, `CORES`; `FLASH`, `XIP` and `RAM`, which are address ranges; `memory`, with the range of each memory under its name: `target::memory::SRAM`; `layout`, with those of `layout`: `target::layout::flash::PARTITION_TABLE`, `target::layout::ram::BOOTLOADER`; `partition_kinds`, with the kinds of [types of the project's own](partitions.md#in-code); and `programs::app`, with `MAIN_STACK_SIZE` and `INTERRUPT_STACK_SIZE` |

Settings are `bool`, `u32`, `&str` or, for a [thread](#threads),
`devkit_config::Thread`, which `thread::Builder::config` takes. Tests on the host
have no target, so no values of the target in `devkit_config::target`. Settings
in the namespace `target` are there too, and cannot have the name of one of those
values.

## Generated files

```
devkit.ncl of each crate of the build
  | the CLI
  +-> rustc: cfgs, opt-level, link arguments
  +-> target/devkit/<target>/<profile>/devkit_config.rs
  +-> target/devkit/<target>/generated/<program>/
        memory.x    the memories, their roles, the sizes of the stacks and the smallest heap,
                    and the address of the partition table
        code.x      the sections of the groups in RAM
        places.x    the output sections of the other places for code
        copy.x      their entries in the table of what the startup code copies
          | -L, for link.x of the arch
```

Each program is linked to memories of its own, so it has its own files. Only the
application's have groups in RAM and other places. An arch whose linker script has
no other places does not include `places.x` and `copy.x`.

A file whose contents stay the same is not written again, so that nothing is
rebuilt for it.

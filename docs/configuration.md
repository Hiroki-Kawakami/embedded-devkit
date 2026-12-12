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
  options = {
    xosc_hz = devkit.int { range = [1000000, 15000000] },
  },
  config.driver_raspberrypi.gpio = devkit.fixed "v1",
  rustc.cfg.rp2040_flash_type = devkit.options.self.flash_type,
}
```

## Layers

`devkit.crate`, `devkit.soc`, `devkit.board` and `devkit.app` make the layer of a
file. They differ in their priority, and in the dependencies they add:

| | priority | added dependencies |
|---|---|---|
| `devkit.crate` | -300 | |
| `devkit.soc` | -200 | `devkit` and `arch` |
| `devkit.board` | -100, plus one for each board it is based on | `devkit`, `soc` and the board it `extends` |
| `devkit.app` | 0 | `devkit`, `soc` and `board` |
| an entry of the app's `targets` | 100 | |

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
| `name` | the crate's name, in `snake_case`; the CLI finds crates by it under `crates/` |
| `kind` | `lib` (default, `bin` for apps) or `proc-macro` |
| `dependencies` | the crates it uses; `arch`, `soc` and `board` are the target's, under those names |
| `extends` | of a board: the board it is based on, by the name after `board_` |
| `options` | its settings |
| `config` | values of settings, by crate |
| `rustc` | how rustc builds it |
| `targets`, `default_target` | of an app: its targets, by name |
| `test_targets` | the targets of its tests, by name |
| anything else | a field of the target |

A target's name, and that of a setting, is in `snake_case`. A crate's `options`,
`rustc` and `dependencies` are its own; those in an entry of `targets` or
`test_targets` belong to the crate that has it.

## Settings

A crate declares its settings in `options`, with a default or without:

```nickel
options = {
  sched_stats = devkit.bool { default = false },
  sys_clock_hz = devkit.int { range = [48000000, 133000000], default = 125000000 },
  flash_type = devkit.choice ["generic", "w25q"] { default = "generic" },
  xosc_hz = devkit.int { range = [1000000, 15000000] },
},
```

The default is the crate's value, at the priority of its layer. Others set it in
`config`, by the crate's name, or by `soc`, `board` or `arch` for those of the
target:

```nickel
config.soc = {
  flash_type = "w25q",
  xosc_hz = 12000000,
},
```

After the merge, each setting of each crate of the build has a value, of what
its declaration allows. A setting without a default has to be set by another
layer. The README of each crate lists its settings.

`devkit.config.<crate>.<setting>` is the value; `devkit.config.self` is the
crate's own. `devkit.options.<crate>.<setting>` is the declaration with its
value.

## The target

The fields of the target are those that the CLI uses. The SoC, its board and the
application set them like settings, in the same order.

| field | |
|---|---|
| `soc`, `board`, `arch` | the target's crates, by the name after `soc_`, `board_` and `arch_`; the board sets `soc`, a target `board` |
| `archs` | of the SoC: the archs it can be built for |
| `triple`, `custom_target` | of the arch: the Rust target, and whether its definition is in the [toolchain](toolchain.md) rather than upstream |
| `toolchain` | of the arch: which toolchain builds it |
| `memory` | the memories |
| `boot_modes`, `boot_mode` | the [boot modes](boot.md#boot-modes), and the one to build for |
| `bootloader` | `crate`, the crate of the bootloader; `flash`, where it is stored, and `sram`, what it uses while it runs, each an `offset` and a `length` in the memory of the same name, or in the one that `memory` names; and `partition_table`, the offset of the [partition table](partitions.md) in the flash, within the bootloader's part |
| `partition_align` | the alignment of partitions of the types `app` and `data` |
| `partitions` | the [partitions](partitions.md) (optional) |
| `code_memory`, `code` | [where groups of code go](code-placement.md) |
| `max_cores`, `cores` | the cores of the SoC, and those to run on |
| `main_stack_size`, `interrupt_stack_size` | in bytes |
| `has` | what it is capable of, as values of the `devkit_has` cfg (optional) |
| `runner` | the [runner](cli.md#runners) to use instead of the SoC's default (optional) |

A memory has an `origin` and a `length` in bytes. `xip = true` is for those that
code is stored in and runs from in place. They cannot be used for data, or for
code that is copied. A SoC leaves out what depends on the board, such as the
length of the flash, and the board completes it. A boot mode names the memories
for code and for data:

```nickel
boot_modes = {
  xip = { code = "flash", data = "sram" },
  lrun = { code = "sram", data = "sram" },
},
```

A board can add memories, and boot modes that use them. If a memory has to be
initialized first, the crate of the layer that defines it does that.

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
| a setting, `devkit.options.self.flash_type` | `#[cfg(name = "w25q")]`, with the values that the setting allows |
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
| `devkit_config::<crate>::<SETTING>` | each setting of each crate of the build: `devkit_config::soc_rp2040::XOSC_HZ` |
| `devkit_config::soc`, `board`, `arch` | those of the target's crates |
| `devkit_config::target` | `ARCH`, `SOC`, `BOARD`, `BOOT_MODE`, `CORES`, `MAIN_STACK_SIZE`, `INTERRUPT_STACK_SIZE`; `FLASH`, `PARTITION_TABLE`, `BOOTLOADER_FLASH`, `BOOTLOADER_SRAM`, `XIP` and `RAM`, which are address ranges; and `memory`, with the range of each memory under its name: `target::memory::SRAM` |

Settings are `bool`, `u32` or `&str`. Tests on the host have no target, so no
`devkit_config::target`.

## Generated files

```
devkit.ncl of each crate of the build
  | the CLI
  +-> rustc: cfgs, opt-level, link arguments
  +-> target/devkit/<target>/<profile>/devkit_config.rs
  +-> target/devkit/<target>/generated/{app,bootloader}/
        memory.x    the memories, their roles, the sizes of the stacks and the smallest heap,
                    and the address of the partition table
        code.x      the sections of the groups in RAM
        places.x    the output sections of the other places for code
        copy.x      their entries in the table of what the startup code copies
          | -L, for link.x of the arch
```

The application and the bootloader are linked to different memories. They have
separate files, and the bootloader's have no groups in RAM or other places. An
arch whose linker script has no other places does not include `places.x` and
`copy.x`.

A file whose contents stay the same is not written again, so that nothing is
rebuilt for it.

# Configuration

Archs, SoCs and boards each have a TOML file in their crate's directory. The CLI
combines those of a target with its part of `devkit.toml`. They are the only
layers with settings; other crates have cargo features.

The CLI rejects keys that it does not know, in these files and in `devkit.toml`.

## Files

### `arch.toml`

| key | |
|---|---|
| `triple` | the Rust target |
| `target-spec` | the file of its definition, if it is not an upstream target (optional) |
| `toolchain` | which [toolchain](toolchain.md) builds it |
| `link-args` | arguments for the linker (optional) |

### `soc.toml`

| key | |
|---|---|
| `has` | what it is capable of, as values of the `devkit_has` cfg (optional) |
| `host-tools` | the tools its runners need, as `nix/lib.nix` names them (optional) |
| `[memory]` | its memories |
| `[boot-mode]` | its [boot modes](boot.md#boot-modes) |
| `[bootloader]` | which parts of the flash and of RAM the bootloader takes: `flash`, where it is stored, and `sram`, what it uses while it runs, each an `offset` and a `length` in the memory of the same name, or in the one that `memory` names; and `partition-table`, the offset of the [partition table](partitions.md) in the flash, within the bootloader's part |
| `[partition-align]` | the alignment of partitions of the types `app` and `data` |
| `[config]` | its settings |
| `[code-memory]` | which memory `ram` is in `[code]`, and other places for code, each named after the memory it is in |
| `[code]` | [where groups of code go](code-placement.md) by default |

### `board.toml`

| key | |
|---|---|
| `soc` | its SoC; only in a board that extends none, or the same as that of the board it extends |
| `extends` | the board it is based on (optional) |
| `has` | added to that of the SoC (optional) |
| `[memory]`, `[boot-mode]` | added to those of the SoC, or overriding single keys of them (optional) |
| `[config]` | its values for the settings of the SoC, and settings of its own (optional) |
| `[code]` | its values for where groups of code go (optional) |

A board that `extends` another is that board, with its own keys added and
overriding as they would those of the SoC. That board may extend another in
turn, but a board extends at most one, and never itself through others. Settings
that a board defines are those of the boards that extend it as well; they cannot
define them again, nor the SoC's. Boards that are named after a SoC, such as
`generic_rp2040`, have nothing but the chip, its flash and its crystal, and are
the bases of the others.

## Memories and boot modes

A memory has an `origin` and a `length` in bytes. `xip = true` is for those that
code is stored in and runs from in place. They cannot be used for data, or for
code that is copied.

```toml
[memory]
sram = { origin = 0x20000000, length = 0x42000 }
flash = { origin = 0x10000000, xip = true }
```

A SoC leaves out what depends on the board, here the length of the flash, and
the board completes it:

```toml
[memory]
flash = { length = 0x200000 }
```

A boot mode names the memories for code and for data:

```toml
[boot-mode]
xip = { code = "flash", data = "sram" }
lrun = { code = "sram", data = "sram" }
```

A board can add memories, and boot modes that use them. If a memory has to be
initialized first, the crate of the layer that defines it does that.

## `config`

A SoC defines the settings, and what they may be:

```toml
[config]
boot-mode = { default = "xip" }
cores = { values = [1, 2], default = 2 }
main-stack-size = { type = "int", range = [1024, 131072], default = 8192 }
```

| definition | values |
|---|---|
| `values` | one of these strings or integers |
| `type = "int"` | an integer in `range`, whose limits are included |
| `boot-mode` | the name of a boot mode, also one of the board; every SoC has this one |

A board defines settings of its own in the same way, as tables in its `[config]`,
next to its values for those of the SoC, which are not tables. They must not have
the name of one of the SoC's:

```toml
[config]
flash-type = "w25q"
console = { values = ["usb", "uart0"], default = "usb" }
```

Otherwise, boards and targets only choose values, which override the `default`.
A board overrides the one it extends, and the target overrides the board:

```
soc.toml (default)  <-  board.toml of the base  <-  ...  <-  board.toml  <-  devkit.toml
```

A setting without a `default` has to be set by the board or target. Only boards
know some values, such as the frequency of the crystal.

The README of each SoC and board lists its settings. The CLI itself uses `arch`,
`boot-mode`, `cores`, `main-stack-size` and `interrupt-stack-size`, so every SoC
has to define these, the last three as integers. The values of `arch` are the
archs the SoC can be built for.

`code` is combined in the same order. Its names are not defined anywhere, as
applications have their own.

## In code

Every crate, and the application, can use these cfgs:

| cfg | |
|---|---|
| `devkit_arch`, `devkit_soc`, `devkit_board` | the names of the layers: `#[cfg(devkit_soc = "rp2040")]` |
| `devkit_has` | each value of `has` |
| `devkit_<setting>` | each setting that is a choice, with `_` for `-`: `#[cfg(devkit_boot_mode = "xip")]` |

`--check-cfg` covers the names and values of all archs, SoCs and boards. Code for
other targets causes no warnings, but misspelled names and values do.

Integers are constants of the SoC's crate: `devkit::soc::config::SYS_CLOCK_HZ`.
Choices of integers are both: `#[cfg(devkit_cores = "2")]` and
`devkit::soc::config::CORES`. The module also has `FLASH`, `PARTITION_TABLE`,
`BOOTLOADER_FLASH`, `BOOTLOADER_SRAM`, `XIP` and `RAM`, which are address ranges,
and `memory`, with the range of each memory under its name, with `_` for `-`:
`config::memory::SRAM`.

Unit tests on the host run without the CLI, so without these cfgs.

## From settings to code

```
arch.toml, soc.toml, board.toml, devkit.toml
  | the CLI
  +-> rustflags: cfgs, link-args
  +-> target/generated/<target>/{app,bootloader}/
        memory.x    the memories, their roles, the sizes of the stacks and the smallest heap,
                    and the address of the partition table
        code.x      the sections of the groups in RAM
        places.x    the output sections of the other places for code
        copy.x      their entries in the table of what the startup code copies
        config.rs   the constants
          | build.rs of the SoC's crate, which finds them by $DEVKIT_GENERATED
          +-> OUT_DIR: link.x of the arch includes the linker scripts,
                       and the crate includes config.rs as `config`
```

The application and the bootloader are linked to different memories. They have
separate files, and the bootloader's have no groups in RAM or other places. An
arch whose linker script has no other places does not include `places.x` and
`copy.x`. In linker scripts, memories have `_` for `-`.

A file whose contents stay the same is not written again. Cargo rebuilds the
SoC's crate if one changes, then the crates that depend on it, and links again.
`devkit-core` and the arch's crate are not rebuilt for them.

`DEVKIT_TARGET` is the name of the target. `devkit` finds the switched target by
it in `.cargo/config.toml`.

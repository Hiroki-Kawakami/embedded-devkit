# CLI

`devkit`, also run as `cargo devkit`, builds and runs a project for its targets.
It needs the devShell. It is in `tools/devkit_cli`, and runs from `$DEVKIT_SRC`,
so it always matches the crates that it links.

## Projects and targets

A project is the directory of the nearest `devkit.toml`, at or above the current
one or the one given with `-C <dir>`.

```toml
default = "pico"

[targets.pico]
board = "raspberrypi_pico"

[targets.pico-ram]
board = "raspberrypi_pico"
runner = "swd"
config = { boot-mode = "lrun" }
```

| key | |
|---|---|
| `default` | the target to use if none is named or switched to |
| `targets.<name>.board` | the board; its SoC follows from it, and the arch from the setting `arch` (required) |
| `targets.<name>.runner` | the runner to use instead of the SoC's default |
| `targets.<name>.config` | [settings](configuration.md#config) |
| `targets.<name>.code` | [where code goes](code-placement.md) |
| `partitions`, `targets.<name>.partitions` | [the partitions of the flash](partitions.md), for all targets or one |

A project may have several targets for the same board.

## Commands

| command | does |
|---|---|
| `targets` | list the targets |
| `switch [target]` | write `.cargo/config.toml` for the target, so plain `cargo` and rust-analyzer build it |
| `build [target] [cargo args]` | `cargo build` for the target, leaving the switched target as it is |
| `run [target] [--runner R] [cargo args]` | `cargo run`: build, then start it with a runner |
| `flash [target] [--runner R] [cargo args]` | build, then write it to flash without starting it |

A target has to come before options, as in `devkit run pico --release`. Without
one, `build`, `run` and `flash` use the switched target, else `default`, else
the only one. `switch` does not consider the one switched to before.

`build`, `run` and `flash` pass the current settings to cargo as environment
variables. They do not need `switch`, and each target has its own build
directory, so going back and forth does not rebuild.

`switch` writes the settings for plain cargo, which keeps using them as they
were then. Run it again after changing `devkit.toml` or the TOML files of
embedded-devkit. Nothing detects that they are out of date.

## Runners

A runner is a way to run an application on the SoC. Each SoC has its own, one of
them the default, and its README describes them. The target's `runner` changes
the default, also for plain `cargo run` after `switch`. `--runner` overrides
both.

`run` starts the application in the way that its [boot mode](boot.md#boot-modes)
calls for. What a runner writes on the way depends on that: it need not write to
the flash if it can do without, though the partition table and the images of
data partitions are always written for the application to read. `flash` always
writes to the flash, whatever the boot mode, and does not start anything. A
runner may not be able to.

cargo calls the runner as `devkit runner [--flash] [--runner R] <target> <elf>`.
To write to the flash, it builds the SoC's bootloader and makes the images that
are stored there. `build` does neither.

### Adding runners

`crates/soc/<soc>/soc.py` defines a subclass of `devkit_cli.soc.Soc` and assigns
it to `SOC`:

```python
class Example(Soc):
    @runner("usb", default=True)
    def run_usb(self, elf):
        self.flash_usb(elf)
        ...

    @flasher("usb")
    def flash_usb(self, elf):
        for offset, path in self.write_files(self.contents(elf)):
            ...
```

Each method takes the path of the application's ELF. What differs between boot
modes is part of the method, which has `self.boot_mode`, rather than a runner of
its own. A runner without a `@flasher` of the same name cannot be used with
`flash`.

| helper | |
|---|---|
| `Soc.contents(elf)` | builds the bootloader, and returns everything to store in the flash, as `Content`s: a name, the offset in the flash and the data |
| `Soc.data_contents()` | of those, the partition table and the images of data partitions |
| `Soc.write_files(contents)` | writes them to `target/image/<target>/`, and returns the offset and file of each |
| `Soc.bootloader_image(elf)` | to be implemented: makes the bootloader's image from its ELF |
| `image.Elf` | the entry point and segments of an ELF file |
| `openocd.OpenOcd` | runs OpenOCD commands, with the OpenOCD of a host tool |
| `process.run` | runs a command, and turns a failure into an error message |
| `process.tool(name)` | the path of a host tool |

The host tools come from the devShell. `host-tools` in `soc.toml` names them.

## Generated files

All are in the project, and none belong in git.

| path | |
|---|---|
| `.devkit` | a link to `$DEVKIT_SRC/crates` |
| `.cargo/config.toml` | written by `switch`: the target's triple, toolchain, flags, runner and environment |
| `target/devkit/<target>/` | cargo's build directory |
| `target/generated/<target>/` | [files for the build scripts](configuration.md#from-settings-to-code), of the application and the bootloader |
| `target/bootloader/<target>/` | cargo's build directory of the bootloader |
| `target/image/<target>/` | what is stored in flash: `bootloader.bin`, `partitions.bin`, `app.bin` and `data/<name>.bin` |

Plain `cargo clean` removes the build directory of the switched target, but not
the generated files, which plain cargo could not make again.

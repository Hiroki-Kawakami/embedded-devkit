# CLI

`devkit` builds and runs a project for its targets, and tests crates. It needs
the devShell. It is in `tools/devkit_cli`, and runs from `$DEVKIT_SRC`, so it
always matches the crates that it builds. It evaluates the
[`devkit.ncl` files](configuration.md) with Nickel, and calls rustc itself, for
each crate.

## Projects and targets

A project is the directory of the nearest `devkit.ncl` of an app, at or above
the current one or the one given with `-C <dir>`.

```nickel
fun devkit => devkit.app {
  name = "hello",
  dependencies = ["devkit_nvs"],
  default_target = "pico",
  targets = {
    pico = { board = "raspberrypi_pico" },
    pico_ram = { board = "raspberrypi_pico", runner = "swd", boot_mode = "lrun" },
  },
}
```

| field | |
|---|---|
| `name` | the application's crate; its source is `src/main.rs` |
| `dependencies` | the crates it uses besides `devkit`, `soc` and `board` |
| `default_target` | the target to use if none is named or switched to |
| `targets.<name>` | a target: its `board`, and what it sets for itself |

The app and each target set [settings, fields of the target](configuration.md)
and cfgs like the other layers, the target over the app: `runner`,
`partitions`, `boot_mode`, `config.soc.sys_clock_hz`. A project may have several
targets for the same board.

## Commands

| command | does |
|---|---|
| `targets` | list the targets |
| `switch [target]` | make the target the one to use, and write `rust-project.json` for rust-analyzer |
| `build [target] [--debug]` | build the application of the target, its bootloader and the [images](#images) for the flash |
| `run [target] [--runner R] [--port P] [--debugger S] [--script FILE] [--plain] [--debug] [-- args]` | build, then start it with a runner, which may take arguments, and show it as `monitor` does, or carry out a script and end |
| `flash [target] [--runner R] [--port P] [--debugger S] [--debug]` | build, then write it to flash without starting it |
| `monitor [target] [--port P] [--plain] [--debug]` | show the logs and output of the program that runs, and send it [commands and input](console.md) |
| `script [target] FILE [--port P] [--debug]` | have it carry out the commands in a file |
| `cmd [target] LINE... [--port P]` | have it carry out commands, each of them quoted |
| `clippy [target] [crate...] [--debug] [-- args]` | check the application, or the named crates of the target, with clippy |
| `test [crate...] [--target T] [-- args]` | build and run the tests of crates |
| `clippy --tests [crate...] [-- args]` | check crates with their tests, for the host |

`devkit <command> --help` describes the arguments, which can come in any order.

Without a target, they use the switched target, else `default_target`, else the
only one. `switch` without one takes `default_target`. If nothing is switched to,
the first build writes `rust-project.json` for its target.

`run` ends with the exit status of the program in the simulator, or of the script.
On a board, the program goes on after either. `monitor`, `script` and `cmd` need
the ELF file of the last build, and build nothing.

`--port` names a serial port, by its path or by the serial number of its USB
device, which stays the same wherever it is connected. What it is depends on
where the target has its console, [`host.console`](configuration.md#the-host):

| `host.console` | without `--port` | with it |
|---|---|---|
| `usb` | the only port with the board's USB IDs; an error if there are several | the board, for the console and to write to |
| `uart` | an error, before anything is built, except for `flash` | the port that the UART is connected to; tools write through the only port with the board's USB IDs |
| `none` | `run` ends once the program is started; `monitor`, `script`, `cmd` and `run --script` are errors | the board to write to |
| `socket` | the simulator | an error |

The `usb` runners write to the board that `--port` names. A runner that goes
through a debugger writes to what that is connected to. `--debugger` names it by
its serial number; without it, there must be only one of the kind that
[`host.debugger`](configuration.md#the-host) of the target says. An error about
several boards or debuggers lists their serial numbers.

Builds are for release, unless `--debug`: with debug assertions and overflow
checks, and without optimization, except in crates that set their own
`rustc.opt_level`. Both have debug information in the ELF, which is not stored
in flash. Each target and profile has its own build directory, so going back and
forth does not rebuild, and a crate is only built again when its sources, its
flags or a crate it depends on change. The bootloader is always built for release.

## Images

`build`, and thus also `run` and `flash`, writes what is stored in the flash to
`target/image/<target>/<profile>/`, whatever the target's boot mode. It fails if
something does not fit.

| file | |
|---|---|
| `bootloader.bin`, `partitions.bin`, `app.bin`, `data/<name>.bin` | the parts, which the runners write each to its place |
| a file of the SoC's own | all of them in one, to release: `flash.bin` of [Espressif's](../crates/soc/esp/README.md#images), `flash.uf2` of [Raspberry Pi's](../crates/soc/rp2/README.md#images) |

For the [simulator](simulator.md#the-file) there is only `app.sim`, which has
everything.

## Tests

`devkit test` builds and runs the tests of the crates it is given, or of all
those that have `test_targets`, for each of them, or for `T` only. A test target
is like an entry of an app's `targets`; one without a `board` runs on the host:

```nickel
test_targets = {
  host = {},
  host_stats = { config.devkit.sched_stats = true },
},
```

What follows `--` goes to the test program: `devkit test devkit -- thread::`.

## Clippy

`devkit clippy` checks the application of the target with clippy, or the
crates of the target that it is given, such as `devkit clippy pico soc_rp2040`.
`devkit clippy --tests` checks crates with their tests on the host, for the
test targets without a board, as `devkit test` builds them. What follows `--`
goes to clippy: `devkit clippy -- -D warnings`.

The crates that are checked are built as before; only those that are checked
are clippy's, which keeps its output apart. A crate that has not changed is not
checked again, and what clippy said about it is shown again.

## Runners

A runner is a way to run an application on the SoC. Each SoC has its own, one of
them the default, and its README describes them; a board can add some. The
target's `runner` changes the default; `--runner` overrides both.

`run` starts the application in the way that its [boot mode](boot.md#boot-modes)
calls for. What a runner writes on the way depends on that: it need not write to
the flash if it can do without, though the partition table and the images of
data partitions are always written for the application to read. `flash` always
writes to the flash, whatever the boot mode, and does not start anything. A
runner may not be able to.

### Adding images and runners

`host.py` in the directory of the SoC's crate has functions that the CLI finds
by their names and marks:

```python
from devkit_cli.host import flasher, runner

def bootloader_image(resolved, elf):
    return ...

def write_release(build):
    (build.dir / "flash.bin").write_bytes(...)

@runner("usb", default=True, selects_by="path")
def run_usb(build, port):
    flash_usb(build, port)
    ...

@flasher("usb", selects_by="path")
def flash_usb(build, port):
    for content in build.contents:
        ...  # build.file(content) to content.offset
```

| | |
|---|---|
| `bootloader_image(resolved, elf)` | returns the bootloader's image, from its ELF as an `image.Elf` |
| `write_release(build)` | writes `build.contents` to `build.dir` as one file |
| `make_images(build)` | instead of these two, for a SoC without a bootloader: writes all that its runners need |
| `PORT_VARIABLE` | an environment variable that names the port to write through, if `--port` does not |
| `BOOT_ROM_USB_ID` | the USB ID of a board whose boot ROM waits for a program, if that is not one of `host.usb_id` |

The images are made before a runner is called. What differs between boot modes is
part of the function, which has `build.boot_mode`, rather than a runner of its
own. A runner without a `@flasher` of the same name cannot be used with `flash`.
One marked with `takes_args=True` gets what followed `--` as `args`, which is an
error for the others, and `scripted`, whether a script follows.

A runner or flasher is marked with what it selects the board by, and gets that:

| `selects_by` | argument | |
|---|---|---|
| `"path"` | `port` | the path of the board's serial port, which nobody else has open meanwhile |
| `"serial"` | `serial` | the serial number of the board, also if `--port` is a path; `None` if it has none and is the only one |
| `"debugger"` | `debugger` | `host.debugger` of the target, with the `serial` number of the one to use |

Without the path, the console stays open, also if the USB device goes and comes
back, but nobody can send anything to it. A serial number that no USB device has
is passed on, as a tool may know a board by another number. Where `host.console`
is `socket`, the runner returns the process of the simulator.

A board can have a `host.py` too, for what [`host`](configuration.md#the-host)
in its `devkit.ncl` cannot express. It comes after that of the SoC, and that of
the board it `extends`. A function of the same name, or a runner or flasher with
the same mark, takes the place of the earlier one. The last runner that is
marked as the default is it.

What is built does not change any more. `build` has:

| | |
|---|---|
| `resolved` | the fields of the target, and `config`, the settings of each crate |
| `elf`, `bootloader` | the paths of the ELFs of the application and of the bootloader, the crate that the target's `bootloader.crate` names |
| `contents` | everything to store in the flash, as `Content`s: a name, the offset in the flash and the data |
| `data` | of those, the partition table and the images of data partitions |
| `file(content)` | the file that has it, in `dir` |
| `dir`, `work` | the directories of the images, which each build starts anew, and of the target, which stays |

What SoCs of a family share is in `devkit_cli.host`, in a module of the family,
as `rp2` and `espressif`. It takes what differs between the chips, such as
addresses, as a `Chip` that the SoC's `host.py` makes. Only `host.py` files use
these modules. For all of them, there are:

| | |
|---|---|
| `image.Elf` | the entry point and segments of an ELF file |
| `openocd.OpenOcd` | runs OpenOCD commands, with the OpenOCD of a host tool and a `debugger` |
| `process.run` | runs a command, and turns a failure into an error message |
| `process.tool(name)` | the path of a host tool |

The host tools come from the devShell, whose `nix/platforms.nix` lists those of
each SoC.

## Generated files

All are in the project, and none belong in git.

| path | |
|---|---|
| `rust-project.json` | written by `switch`: the crates of the target as rust-analyzer sees them |
| `target/devkit/<target>/<profile>/` | the build directory, with `devkit_config.rs`, and `clippy/` for what clippy checks |
| `target/devkit/<target>/generated/` | [linker scripts](configuration.md#generated-files), of the application and the bootloader |
| `target/devkit/test/<crate>/<test target>/` | the build directories of tests |
| `target/devkit/resources/<crate>/` | the [resources](resources.md) of crates |
| `target/devkit/index.json`, `switched` | the crates that the CLI found, and the switched target |
| `target/image/<target>/<profile>/` | the [images](#images), and what runners make from them; each build starts it anew |

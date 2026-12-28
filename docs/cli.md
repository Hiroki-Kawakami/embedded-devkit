# CLI

`devkit` builds and runs a project for its targets, and tests crates. It needs
the devShell. It is in `tools/devkit_cli`, and runs from `$DEVKIT_SRC`, so it
always matches the crates that it builds. It evaluates the
[`devkit.ncl` files](configuration.md) with Nickel, and calls rustc itself, for
each crate.

## Projects and targets

A project is the directory of the nearest `devkit.ncl` that has `targets`, at or
above the current one or the one given with `-C <dir>`. With one application, it
is that of the app:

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

A project can have several applications under `apps`, for which its `devkit.ncl`
is a [`devkit.project`](configuration.md#programs), and crates of its own under
`crates`. It can also [name directories with
others](configuration.md#the-crates-of-a-project).

## Commands

| command | does |
|---|---|
| `targets` | list the targets |
| `switch [target]` | make the target the one to use, and write `rust-project.json` for rust-analyzer |
| `build [target] [--debug]` | build the application of the target, its other [programs](configuration.md#programs) and the [images](#images) for the flash |
| `run [target] [--runner R] [devices] [--headless] [--script FILE] [shown] [--debug] [-- args]` | build, then start it with a runner, which may take arguments, and show it in a [window](cockpit.md), or carry out a script and end |
| `flash [target] [--runner R] [devices] [--debug]` | build, then write it to flash without starting it |
| `cockpit [target] [--runner R] [devices] [shown] [--debug] [-- args]` | show it in a window: the one that runs on the board, or the last build in a simulator that this starts, which gets the args |
| `monitor [target] [devices] [--instance ID] [shown] [--debug]` | show the logs and output of the program that runs, and send it the lines that are typed |
| `script [target] FILE [devices] [--instance ID] [--debug]` | have it carry out the commands in a file |
| `cmd [target] LINE... [devices] [--instance ID] [--debug]` | have it carry out commands, each of them quoted |
| `devices` | list the [devices](#devices) that are connected |
| `devices name NAME DEVICE`, `devices unname NAME` | give a device a name, for all projects, or remove it |
| `use [target] [device] [devices]` | make the target keep to devices, or show those that it keeps to |
| `use [target] --clear` | find the devices again |
| `clippy [target] [crate...] [--debug] [-- args]` | check the application, or the named crates of the target, with clippy |
| `test [crate...] [--target T] [-- args]` | build and run the tests of crates |
| `clippy --tests [crate...] [-- args]` | check crates with their tests, for the host |

`[devices]` are the options that name [devices](#devices), and `[shown]` those that
choose [what is shown](console.md#monitor). `--instance` is for the simulator, if
[several](simulator.md#sharing-the-program) run.
`devkit <command> --help` describes the arguments, which can come in any order.

Without a target, they use the switched target, else `default_target`, else the
only one. `switch` without one takes `default_target`. If nothing is switched to,
the first build writes `rust-project.json` for its target.

`run` shows the program in the terminal, as `monitor` does, with `--headless` or if
the devShell has no window. It then ends with the exit status of the program in
the simulator, and with `--script` with that of the script. On a board, the program
goes on after either. `cockpit`, `monitor`, `script` and `cmd` need the ELF file of
the last build, and build nothing.

Builds are for release, unless `--debug`: with debug assertions and overflow
checks, and without optimization, except in crates that set their own
`rustc.opt_level`. Both have debug information in the ELF, which is not stored
in flash. Each target and profile has its own build directory, so going back and
forth does not rebuild, and a crate is only built again when its sources, the
environment variables that it reads with `env!` or `option_env!`, its flags or a
crate it depends on change. The bootloader is always built for release, and
procedural macros without optimization, unless they set `rustc.opt_level`. A
second build of the same target waits for the first.

A build ends with what it takes of the flash, each program of its part, and of
the RAM, where `static` is all but the heap, with the stacks. It repeats the
warnings of crates that it does not compile again. What OpenOCD and other tools
say is shown if they fail.

On a terminal, a line shows the progress, and esptool and picotool show theirs.
With a [window](cockpit.md), it is the last lines of theirs, until they are done.
Anywhere else, each crate has a line of its own, and there are no colors.
`NO_COLOR` turns them off on a terminal too. `-v`, for `build`, `run`, `flash`,
`clippy` and `test`, shows each crate and all that the tools say.

## Devices

A device is named by the path of its serial port, by its USB serial number,
which stays the same wherever it is connected, or by the name that `devices name`
gave it:

| option | names |
|---|---|
| `--port` | what has the console, and what to write to the flash through |
| `--console-port` | only the former; not for `flash` |
| `--flash-port` | only the latter; for `run`, `flash`, `cockpit` and `use` |
| `--debugger` | the debugger, for a runner that goes through one, such as `swd`; for `run`, `flash`, `cockpit` and `use` |

For each of the three uses, it is the device of the option, `--port` after the
others, else that of the environment variable of the SoC's tools, if they have
one, such as `ESPTOOL_PORT`, which is like `--port`, else what the target keeps
to by `use`. Otherwise it is found:

- What to write through is the only device with the board's USB IDs, and the
  debugger the only one of the kind that
  [`host.debugger`](configuration.md#the-host) says. An error about several of
  them lists their serial numbers.
- Where the console is depends on [`host.console`](configuration.md#the-host).
  For `usb`, it is the board that is written to, and the other way round if only
  the console is named. For `uart`, it has to be named, except for `flash`. For
  `none`, `run` ends once the program is started, and what needs a console is an
  error. For `socket`, the simulator, naming any device is an error.

A runner that goes through a debugger writes to what that is connected to, and
`--flash-port` is an error; `--port` is then for the console only. `--debugger`
is an error for the other runners. What a target keeps to is not, so that it can
have devices for several runners.

```sh
devkit devices name board1 /dev/cu.usbmodem1101
devkit use pico board1             # the same as --port board1
devkit use pico --debugger probe1  # besides that
devkit run pico                    # on board1, wherever it is connected
devkit run pico --runner swd       # through probe1
```

`use` keeps the serial number of a device, its path if it has none of its own, or
its name if it was given by that. If the device is not connected, commands fail
rather than take another. Only what has a serial port or is a debugger can be
given a name or used, so not a board whose boot ROM waits for a program.

The names are in `$XDG_CONFIG_HOME/embedded-devkit/devices.json`, by default in
`~/.config`, and what the targets keep to in `target/devkit/devices.json` of the
project.

## Images

`build`, and thus also `run` and `flash`, writes what is stored in the flash to
`target/image/<target>/<profile>/`, whatever the target's boot mode. It fails if
something does not fit.

| file | |
|---|---|
| `bootloader.bin`, `partitions.bin`, `<partition>.bin` for those with a program, such as `app.bin`, and `data/<partition>.bin` | the parts, which the runners write each to its place |
| a file of the SoC's own | all of them in one, to release: `flash.bin` of [Espressif's](../crates/soc/esp/README.md#images), `flash.uf2` of [Raspberry Pi's](../crates/soc/rp2/README.md#images) |

For the [simulator](simulator.md#the-file) there is only `app.sim`, which has
everything.

## Tests

`devkit test` builds and runs the tests of the crates it is given, or of all
those that have `test_targets`, for each of them, or for `T` only. A test target
is like an entry of a project's `targets`; one without a `board` runs on the host:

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
the flash what it loads into RAM, though the partition table and all other images
are always written for the application to read. `flash` always writes to the
flash, whatever the boot mode, and does not start anything. A runner may not be
able to.

### Adding images and runners

`host.py` in the directory of the SoC's crate has functions that the CLI finds
by their names and marks:

```python
from devkit_cli.host import Image, flasher, resetter, runner

def bootloader_image(scope, builder, partition):
    elf = builder.program(partition["program"])
    return Image(make=lambda place: ...)  # from elf.read()

def write_release(build):
    (build.dir / "flash.bin").write_bytes(...)

@runner("usb", default=True, selects_by="path")
def run_usb(build, port):
    flash_usb(build, port)
    yield
    ...  # start it

@flasher("usb", selects_by="path")
def flash_usb(build, port):
    for content in build.contents:
        ...  # build.file(content) to content.offset

@resetter("usb", selects_by="path", tool="esptool")
def reset_usb(build, port):
    ...  # start what the flash has, whatever the program does
```

| | |
|---|---|
| `<type>_image(scope, builder, partition)` | returns the `Image` of each [partition of the type](partitions.md#types-of-your-own), and of each program of [`layout.flash`](configuration.md#layout), such as `bootloader`. That one has no `kind`, and a `partition` with only `name`, `type` and `program` |
| `write_release(build)` | writes `build.contents` to `build.dir` as one file |
| `make_images(build)` | instead of these, for a SoC whose flash is not written: writes all that its runners need |
| `PORT_VARIABLE` | an environment variable that names a [device](#devices) as `--port` does |
| `BOOT_ROM_USB_ID` | the USB ID of a board whose boot ROM waits for a program, if that is not one of `host.usb_id` |

A runner is a generator. It writes the flash and leaves the chip stopped, then
yields once, and starts the program after that. The console is connected in
between, so that nothing of the program is missed. If that fails, the runner is
closed at its `yield`, and must not start the program.

The images are made before a runner is called. What differs between boot modes is
part of the function, which has `build.boot`, the parameters of the mode, rather
than a runner of its own. A runner without a `@flasher` of the same name cannot be
used with `flash`. One marked with `takes_args=True` gets what followed `--` as
`args`, which is an error for the others, `scripted`, whether a script follows, and
`view`, the socket for [the screen](simulator.md#options) that a window shows, or None.

The [cockpit](cockpit.md#reset) resets the board with the `@resetter` of the name of
the runner, and says that `tool` does it. Without one, it gives the program the
`reset` command. Its Download and Run call the runner again.

A runner, flasher or resetter is marked with what it selects the board by, and gets that:

| `selects_by` | argument | |
|---|---|---|
| `"path"` | `port` | the path of the board's serial port, which nobody else has open meanwhile |
| `"serial"` | `serial` | the serial number of the board, also if `--port` is a path; `None` if it has none and is the only one |
| `"debugger"` | `debugger` | `host.debugger` of the target, with the `serial` number of the one to use |

A console on a UART stays open meanwhile if the tool does not use its port, but
nobody can send anything to it. A serial number that no USB device has is passed
on, as a tool may know a board by another number. Where `host.console` is
`socket`, the runner starts the simulator, and waits for its end after the
`yield`.

A board can have a `host.py` too, for what [`host`](configuration.md#the-host)
in its `devkit.ncl` cannot express, and so can a project, next to its
`devkit.ncl`. They come in this order: the types of partitions that every target
has, in `devkit_cli/host/images.py`, the SoC, the boards, each after the one it
`extends`, and the project. A function of the same name, or a runner, flasher
or resetter with the same mark, takes the place of the earlier one. The last runner that is
marked as the default is it.

What is built does not change any more. `build` has:

| | |
|---|---|
| `resolved` | the fields of the target, and `config`, the settings of each crate |
| `programs`, `elf` | the path of the ELF of each [program](configuration.md#programs), by its name, and that of the application that starts |
| `boot_mode`, `boot` | the name of the [boot mode](boot.md#boot-modes), and its parameters |
| `contents` | everything to store in the flash, as `Content`s: a name, the offset in the flash, the data, the room that it has, and the names of the programs that it is made of |
| `file(content)` | the file that has it, in `dir` |
| `dir`, `work` | the directories of the images, which each build starts anew, and of the target, which stays |

What SoCs of a family share is in `devkit_cli.host`, in a module of the family,
as `rp2` and `espressif`. It takes what differs between the chips, such as
addresses, as a `Chip` that the SoC's `host.py` makes. Only `host.py` files use
these modules. For all of them, there are:

| | |
|---|---|
| `image.Elf` | the entry point and segments of an ELF file |
| `host.loading` | what `load` of a boot mode says: the programs to load into RAM, and what is still to be stored |
| `openocd.OpenOcd` | runs OpenOCD commands, with the OpenOCD of a host tool and a `debugger`; with `paused`, some before and some after a `with` |
| `process.run` | runs a command, and turns a failure into an error message, after what the command said; one that `shows_progress` has the terminal, or one of its own below the line of the task |
| `terminal.task` | within `with`, says what is being done, and at the end how long it took |
| `process.tool(name)` | the path of a host tool |

The host tools come from the devShell, whose `nix/platforms.nix` lists those of
each SoC.

## Generated files

All are in the project, and none belong in git.

| path | |
|---|---|
| `rust-project.json` | written by `switch`: the crates of the target as rust-analyzer sees them |
| `target/devkit/<target>/<profile>/` | the build directory, with `devkit_config.rs`, and `clippy/` for what clippy checks |
| `target/devkit/<target>/generated/` | [linker scripts](configuration.md#generated-files), of each program |
| `target/devkit/<target>/programs/<program>/` | the build directories of a program with an arch or settings of its own |
| `target/devkit/host/<toolchain>/` | procedural macros, which all targets and profiles share |
| `target/devkit/test/<crate>/<test target>/` | the build directories of tests |
| `target/devkit/resources/<crate>/` | the [resources](resources.md) of crates |
| `target/devkit/project.json`, `index.json`, `switched`, `devices.json` | what the project's `devkit.ncl` says about it, the crates that the CLI found, the switched target, and the devices that targets keep to |
| `target/image/<target>/<profile>/` | the [images](#images), and what runners make from them; each build starts it anew |

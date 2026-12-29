# Cockpit

`devkit run` shows the program in a window, `devkit-cockpit` of
`tools/devkit_cockpit`, for a board and for the [simulator](simulator.md) alike:
its log, its commands, and the build, which can be made again from there. With a
simulator, it also shows [the board](#the-board-in-the-simulator).

```sh
devkit run pico         # builds, writes, starts and shows it
devkit cockpit pico     # shows the one that runs on the board
devkit cockpit sim      # starts a simulator with the last build
devkit run --headless   # shows it in the terminal
```

There is one on macOS. Elsewhere, and in a devShell with [`cockpit =
false`](toolchain.md), `devkit run` shows the program in the terminal, and
`devkit cockpit` is an error.

`devkit run` and `devkit cockpit` end once the window is closed. The program on a
board goes on. A simulator belongs to its window: it ends with it, unless
[others](simulator.md#sharing-the-program) still use it. The window stays once the
program is over, to start it again or to read the log.

## Starting the program

The first button does one of three things. The arrow next to it chooses which, for
this window and later ones. All three have keys.

| | | on a board | in the simulator |
|---|---|---|---|
| Reset | ⇧⌘R | starts the program again | the same |
| Download | ⌘D | writes the last build and starts it | loads the last build and starts it |
| Run | ⌘R | builds, writes and starts it | builds and starts it |

If a build fails, the program goes on, and "Build failed" leads to the errors.
Run reads the `devkit.ncl` files again. Everything is started by the runner that
the window was opened with.

A simulator also loads each new build that something else makes, such as `devkit
build` in a terminal. The menu of the arrow turns this off; the window then says if
there is a newer build. "Power off" ends the program as if the board had lost
its power, and Download and Run turn it on again.

The camera saves a picture of the display, from the `capture` command. On a board,
the program has to register it with
[`devkit_harness`](../crates/lib/harness/README.md).

At the right is how the program is, and for a board, the name that [`devkit
devices`](cli.md#devices) gave it, or its port. With the pointer on it, there is more
to tell the board by, and what resets it.

### Reset

The CLI resets the board with the tool of the [runner](cli.md#runners), as `devkit
run` does to start the program, so this also works after a panic or a fault, or if the
program hangs. A program that was loaded into RAM is gone after that. The
simulator resets itself.

| | by |
|---|---|
| ESP32 | esptool, through the port that is written to |
| RP2040, RP2350 with the runner `swd` | OpenOCD, through the debugger |
| RP2040, RP2350 with the runner `usb` | the `reset` [command](console.md#commands), which the program has to register with `devkit_harness`, and only answers while it runs |

`devkit cockpit` takes the runner and the [devices](cli.md#devices) for this as
`devkit run` does. `devkit cmd reset` and the `reset` of a script are always the
command.

## Log

Each log has its time in seconds, its level and its module. What the program
prints is in between, as it comes. The report of a panic or a fault is in one
piece, with the calls that led to it, which need [the ELF file of the
program](console.md#monitor). The calls in `core`, `alloc` and `std` and the
registers are folded.

The level and the search, for a part of the text or of the module, choose which
lines are shown, also of those that came before. Logs and the standard output can be
hidden. `devkit run` and `devkit cockpit` take the options of
[`monitor`](console.md#monitor) for what is chosen at first. The newest line is kept
in sight until the log is scrolled up; "Newest" goes back to it. The last 50000
lines are kept. The field below is for the standard input.

"Log below" keeps the log in sight below the other tools.

## Commands

The [commands](console.md#commands) of the program, and those of the simulator or
of the tools, each with a form for its arguments. The field below takes a line as
`devkit cmd` does. The answers are listed with the newest first. Pictures are shown,
and all data can be saved.

"Run script…" carries out a [script](console.md#commands) and stops at the first
error. While it runs, nobody else can send anything to the program. A `quit` ends
the script, but not the simulator.

## The board in the simulator

It is there once the program sets up the display. The mouse is a finger on the
screen, and "Show touches" has a ring where it is. The picture can fit the window, or
be a part of its size, where at 100% a pixel is one of the host's. It can be turned,
which also turns the board for its [IMU](../crates/driver/sim/imu/README.md).

Below, as high as the line above it is dragged to, are the devices of the board that
have something to show or to change:

| | |
|---|---|
| Display | how bright it is; "Dim the picture" shows it so |
| IMU | whether it turns with the picture, how the board lies, and "Shake" |
| SD Card | the [card](simulator.md#sd-cards) that is in the slot, or was last, and why it could not be inserted; "Choose…" inserts a file or a directory. Another "Access" takes the card out and inserts it again |
| Audio | whether headphones are in the jack, what the [sound](simulator.md#audio) comes out of, and how loud it is. The volume and the mute are those of the host, and the program knows nothing of them |

What is around the screen is `case.svg` in the directory of the board's crate, or of
one that it extends. The `viewBox` of the file starts at 0, and a `rect` with the
id `screen-area` and no transforms is where the screen goes. Without a file, there is
only the screen.

## Settings

The sizes of the window and the regions, what the first button does, whether the log
is below the other tools, what shows around and on the screen, and the volume and the
mute are kept in `cockpit` in
`$XDG_CONFIG_HOME/embedded-devkit` or `~/.config/embedded-devkit`.

## Building

The crate only depends on `protocol` of [`tools/devkit_console`](console.md#tools)
and on [Lorius](https://github.com/Hiroki-Kawakami/Lorius), which makes the window.
It also compiles `src/view/protocol.rs` of the simulator. `nix/cockpit.nix` has the
hash of the commit that `Cargo.toml` pins.

```sh
cd tools/devkit_cockpit
nix-shell -p cargo rustc apple-sdk_27 --run "cargo test"
```

The tests use the window without showing it. With `--features lorius/automation`,
the command `lorius` can drive one that is shown.

The CLI builds and writes for the window: each asks and tells the other in lines of
text, which `src/cli.rs` and `cockpit.py` of `tools/devkit_cli` have.

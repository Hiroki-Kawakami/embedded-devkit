# Cockpit

`devkit run` shows the program in a window, `devkit-cockpit` of
`tools/devkit_cockpit`, for a board and for the [simulator](simulator.md) alike:
its logs and output, a field for its standard input, whether it runs, and a
button that [resets](#reset) it.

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
program is over, for a reset or to read the log.

## Log

Each log has its time in seconds, its level and its module. What the program
prints is in between, as it comes. The report of a panic or a fault is marked,
with the calls that led to it, which need [the ELF file of the
program](console.md#monitor).

The level, the module and the search choose which lines are shown, also of those
that came before. Logs and the standard output can be hidden. `devkit run` and
`devkit cockpit` take the options of [`monitor`](console.md#monitor) for what is
chosen at first. The newest line is kept in sight as long as "Follow" is on. A line
is cut where the window ends. The last 50000 lines are kept.

## Reset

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

## Settings

The width of the region at the right is kept in `cockpit` in
`$XDG_CONFIG_HOME/embedded-devkit` or `~/.config/embedded-devkit`.

## Building

The crate only depends on `protocol` of [`tools/devkit_console`](console.md#tools)
and on [Lorius](https://github.com/Hiroki-Kawakami/Lorius), which makes the window.
`nix/cockpit.nix` has the hash of the commit that `Cargo.toml` pins.

```sh
cd tools/devkit_cockpit
nix-shell -p cargo rustc apple-sdk_26 --run "cargo test"
```

The tests use the window without showing it. With `--features lorius/automation`,
the command `lorius` can drive one that is shown.

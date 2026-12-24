# Simulator

`devkit-simulator`, in `tools/devkit_simulator`, runs applications on the host. It
executes RISC-V instructions, on a virtual SoC with devices of its own. It does
not imitate a real SoC, and does not run the binaries for one.

To the crates and the CLI, the virtual SoC is a SoC like any other:
[`soc_sim`](../crates/soc/sim/README.md), with
[boards](../crates/board/generic_sim/README.md) and a `soc.py`, whose runner starts
the simulator rather than a tool that writes to a chip. An application runs in it
once it has a target with such a board:

```nickel
targets = {
  pico = { board = "raspberrypi_pico" },
  sim = { board = "generic_sim" },
},
```

```sh
devkit run sim
devkit run sim -- --timeout 10
```

The kernel, the interrupts and the drivers above the devices run as they do on a
chip, so what they do there is what is tested. Timing is not: instructions take
the time that the host needs for them.

## The machine

| | |
|---|---|
| harts | RV32I with the extensions of the target's arch out of M, A, F and C, Zicsr and Zifencei, in machine mode only |
| interrupts | the ACLINT for timers and software interrupts, and the PLIC for devices |
| memory protection | 16 entries of the PMP, with the rule locking bypass of Smepmp, by which `soc_sim` guards stacks |
| time | `mtime` counts microseconds of real time, and of what is [skipped](#skipping-idle-time) |

Each hart runs on a thread of the host, so harts run at the same time and in no
fixed order. Accesses to memory are as weakly ordered as those of the host.

These are exceptions rather than supported, so that programs do not come to rely
on them:

- misaligned accesses;
- accesses to addresses without memory or a register, and to registers other than
  as whole words;
- atomic instructions on registers;
- instructions of extensions that the target does not have.

Instructions are decoded once and kept, so that code that was written has no
effect before `fence.i`. The PMP's permission to execute is only checked as
instructions are decoded. `mcycle` counts the nanoseconds of `mtime`, and there is no
`minstret`.

An exception without a handler ends the program with an error.

## The file

`devkit build` writes `target/image/<target>/<profile>/app.sim`, which has all
that the simulator needs: the harts and memories of the target, the partition
table, the images of data partitions and the ELF. It runs elsewhere, too:

```sh
devkit-simulator app.sim
```

It is a text of lines up to an empty one, then the data that the lines tell the
sizes of, in their order:

```
devkit-simulator 1
isa rv32imafc
cores 2
ram 0x80000000 0xa0000
flash 0x40000000 0x1000000
table 0x0 0x1000 48
data 0x200000 0x10000 5120
elf 1843200
```

`ram` and `flash` have an address and a size, and there can be several `ram`.
`table`, the partition table, and `data` have an offset in the flash, the size of
what they replace there, and that of their data. The file is replaced at once,
and only if it changes.

## Start

There is no bootloader. The simulator copies the segments of the ELF to where
they are loaded, also to the flash, and starts hart 0 at the entry point. A reset
does all of this again.

As a file is loaded, its partition table and images are written to the flash. The
rest stays as the program left it, such as an `nvs` partition, unless the table
or the size of the flash changes, which erases all of it. A reset leaves the flash
as it is.

`devkit run` keeps the contents in `target/devkit/<target>/flash.bin`. Deleting the
file erases the flash. Only one simulator at a time can use it.

## Options

The runner passes on what follows `--`, and sets `--flash`.

| option | |
|---|---|
| `--flash PATH` | keeps the contents of the flash in this file; without it, the flash is erased at first |
| `--control PATH` | makes a Unix socket there, which takes [commands](#control) |
| `--timeout SECONDS` | stops after this time, with exit status 124 |
| `--skip-idle` | skips the time in which [nothing happens](#skipping-idle-time) |

A program goes on until it calls `soc_sim::system::exit`, whose argument is the exit
status, also after a panic.

### Skipping idle time

With `--skip-idle`, a program that sleeps for a minute is done at once. When all
harts wait in `wfi` and no device works on anything, time goes on to the next
timer, or to the next frame while the display is on. The program sees every timer
and frame in the same order as without, and its clocks show the time that it
waited for. While anything runs, time passes as it does for the host.

`--timeout` is in real time, and so is the time between [commands](#control): more
of the program's time passes in it, by as much as the program is idle. A
program that never ends keeps the host busy.

## Control

There is no window. With `--control`, another process uses the display and the
touch panel, over a socket that stays across resets:

```sh
devkit run sim -- --control /tmp/sim.sock
echo "down 360 400" | nc -U /tmp/sim.sock
```

Each line is a command, answered by a line: `ok`, or `error: ` and why.

| command | |
|---|---|
| `down X Y [ID]` | a finger touches the panel here, in its coordinates; `ID` tells it from others, and is 0 if left out |
| `move X Y [ID]` | the finger is here now; the same as `down` |
| `up [ID]` | it does not touch any more |
| `capture PATH` | writes what the display shows as a PNG file, and answers its size and brightness, which the picture leaves out |
| `reset` | starts the program again, and answers once it has started |
| `quit` | ends the simulator, with exit status 0 |
| `help` | lists the commands |

A tap is `down` and `up`, a drag several `move` with some time in between. The
program gets each of them, also if it is late. A reset lifts all fingers. A
relative `PATH` is from where the simulator was started. Programs that draw in the
buffer that is shown may be half done in a picture, as they are on a display.

## As a library

`devkit_simulator::session::Session` is what lasts: it runs machine after
machine, across resets and other files, on a thread of its own.

| | |
|---|---|
| `load(file)` | ends the program and starts that of the file; if the file cannot be read, the program goes on |
| `reset()` | starts the program again as it was loaded, also one that is over |
| `quit()` | ends the session |
| `state()`, `wait(timeout)` | whether the program runs, or how it ended |
| `execute(line)` | carries out a [command](#control) |
| `devices()` | the devices that have more than commands, such as `display.screen()` and `touch.down(..)` |

## Devices

A device has a window of registers in the address space, and may have an interrupt
line. It takes large data by its address in memory. In the simulator, each is a
file in `src/devices/`, of two sides:

| | lasts | |
|---|---|---|
| `Device` | until a reset | the registers; raises and lowers its `Line` without knowing what that leads to, and may `run` on a thread of its own, where it waits with a `Waiter`, by which the clock knows that it is idle |
| `Part` | as long as the session | makes the `Device` for each start; has the state that a reset leaves as it is, what the device uses of the host, and commands |

`Devices::new` lists them, with their addresses and interrupts. Nothing else has
to change for a new one.

The registers of a device are defined once, as constants in a `protocol.rs` that
depends on nothing: that of the [SoC](../crates/soc/sim/src/protocol.rs), or of
the device's driver. The simulator compiles the same file. It has the address and
the interrupt, too, which no other device may have.

The simulator always has all devices, and no settings for them: what differs
between boards, such as the size of the screen, a driver writes to the device's
registers. A board has those that it registers drivers for:

| | driver |
|---|---|
| a display of one layer, in RGB565 or BGR888, at 60 frames a second | [`driver_sim_display`](../crates/driver/sim/display/README.md) |
| a touch panel of up to 10 fingers | [`driver_sim_touch`](../crates/driver/sim/touch/README.md) |

## Tests

```sh
cd tools/devkit_simulator
cargo test --release
```

This does not include [riscv-tests](https://github.com/riscv-software-src/riscv-tests),
which Nix builds. On `aarch64-darwin`:

```sh
nix build .#checks.aarch64-darwin.simulator
```

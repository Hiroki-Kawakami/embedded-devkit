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
| time | `mtime` counts microseconds of real time |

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
instructions are decoded. `mcycle` counts nanoseconds of real time, and there is no
`minstret`.

An exception without a handler ends the simulator with an error.

## Start

There is no bootloader. The simulator copies the segments of the ELF to where
they are loaded, also to the flash, and starts hart 0 at the entry point. A reset
does all of this again.

The flash is the file `target/devkit/<target>/flash.bin`. The runner writes the
partition table and the images of data partitions to it. The rest stays as
the program left it, such as an `nvs` partition, unless the partitions change,
which erases all of it. Deleting the file does as well.

## Options

The runner passes on what follows `--`, and sets the others from the target.

| option | |
|---|---|
| `--timeout SECONDS` | stops after this time, with exit status 124 |
| `--isa`, `--cores` | the extensions and number of harts |
| `--ram ADDRESS:SIZE` | a memory |
| `--flash ADDRESS:SIZE:FILE` | the flash, and the file that keeps its contents |

A program goes on until it calls `soc_sim::system::exit`, whose argument is the exit
status, also after a panic.

## Devices

A device has a window of registers in the address space, and may have an interrupt
line. It takes large data by its address in memory. In the simulator, a device is a
`Device` in `src/devices/`, a file for each. It raises and lowers its `Line`
without knowing what that leads to.

The registers of a device are defined once, as constants in a `protocol.rs` that
depends on nothing: that of the [SoC](../crates/soc/sim/src/protocol.rs), or of
the device's driver. The simulator compiles the same file.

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

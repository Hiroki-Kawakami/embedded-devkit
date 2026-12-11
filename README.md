# embedded-devkit
Common development environment for embedded devices

It replaces vendor SDKs with Rust crates of its own, from the bootloader and the
register definitions up to a preemptive kernel and an async executor. Cargo
builds everything, the `devkit` CLI selects the target and runs the result, and
Nix provides the tools.

| SoC | boards |
|---|---|
| [RP2040](crates/soc/rp2040/README.md) | [generic](crates/board/generic_rp2040/README.md), [Raspberry Pi Pico](crates/board/raspberrypi_pico/README.md) |
| [RP2350](crates/soc/rp2350/README.md), Arm or RISC-V cores | [generic](crates/board/generic_rp2350/README.md), [Raspberry Pi Pico 2](crates/board/raspberrypi_pico2/README.md) |
| [ESP32-C6](crates/soc/esp32c6/README.md) | [generic](crates/board/generic_esp32c6/README.md), [Seeed Studio XIAO ESP32C6](crates/board/xiao_esp32c6/README.md) |
| [ESP32-P4](crates/soc/esp32p4/README.md), revisions before 3 | [generic](crates/board/generic_esp32p4/README.md), [M5Stack Tab5](crates/board/m5stack_tab5/README.md) |

## Use from another project

This is how it works for now, and may still change.

A project's `flake.nix` builds its devShell from the SoCs it targets. The shell
holds their Rust toolchains and host tools and the `devkit` CLI (also run as
`cargo devkit`).

```nix
inputs.embedded-devkit.url = "github:<owner>/embedded-devkit";

devShells.default = embedded-devkit.lib.mkShell {
  inherit system;
  socs = [ "rp2040" ];
  packages = [ ];   # extra packages
};
```

The project's `devkit.toml` names its targets:

```toml
default = "pico"

[targets.pico]
board = "raspberrypi_pico"
```

`Cargo.toml` takes the crates through `.devkit`, a link to embedded-devkit's
`crates` that the CLI creates, so the flake input is all that has to be updated:

```toml
[dependencies]
devkit = { path = ".devkit/devkit" }
```

The application starts at the function that it gives to `devkit::entry!`, as in
[`examples/hello`](examples/hello/src/main.rs). `devkit run` builds and starts
it. [The CLI](docs/cli.md) has the other commands, and
[configuration](docs/configuration.md) what else `devkit.toml` can set.

`.devkit`, `.cargo/config.toml` and `target/` are generated; keep them out of
git.

## Development

`nix develop`, or direnv with the `.envrc`, enters a devShell with the tools of
every SoC. In this repository, its `DEVKIT_SRC` is the working tree, so changes
to the crates and the CLI apply at once. Nix itself only sees files that git
tracks: `git add` new ones that it reads, such as an `arch.toml` or `soc.toml`.

### Build and run

```sh
cd examples/hello
devkit build
devkit run
```

`examples/hello` uses the `swd` runner. The README of each SoC tells what its
runners need, and that of the board where the console is.

### Unit tests

The crates that do not depend on the hardware are tested on the host:

```sh
cargo test --manifest-path crates/core/Cargo.toml
cargo test --manifest-path crates/core/Cargo.toml --features sched-stats
cargo test --manifest-path crates/boot/Cargo.toml
cargo test --manifest-path crates/log/Cargo.toml
cargo test --manifest-path crates/driver/generic/gpio_led/Cargo.toml
cargo test --manifest-path crates/driver/generic/gpio_button/Cargo.toml
```

`devkit-core` has a platform and threads of its own on an OS, which the tests
of all crates run on. Its tests cover what the scheduler decides and the waiting
of locks, channels and executors, but not register switching or interrupt
timing, which take a test on the hardware.

These commands create a `Cargo.lock` next to each crate. Only the lock files of
`examples/` and of the bootloaders belong in git.

### Clippy

On the host for `devkit-core`, and from a project for what is built for a
target:

```sh
cargo clippy --manifest-path crates/core/Cargo.toml --tests
cargo clippy --manifest-path crates/driver/generic/gpio_led/Cargo.toml --tests
cargo clippy --manifest-path crates/driver/generic/gpio_button/Cargo.toml --tests

cd examples/hello
devkit switch pico
cargo clippy --release -p devkit-core -p driver-gpio-led -p arch-armv6m -p driver-arm -p driver-raspberrypi -p driver-synopsys -p soc-rp2 -p soc-rp2040 -p board-generic-rp2040 -p board-raspberrypi-pico
devkit switch pico2
cargo clippy --release -p devkit-core -p driver-gpio-led -p arch-armv8m -p driver-arm -p driver-raspberrypi -p driver-synopsys -p soc-rp2 -p soc-rp2350 -p board-generic-rp2350 -p board-raspberrypi-pico2
devkit switch pico2-riscv
cargo clippy --release -p devkit-core -p driver-gpio-led -p arch-riscv -p arch-rv32imac -p driver-arm -p driver-raspberrypi -p driver-synopsys -p soc-rp2 -p soc-rp2350 -p board-generic-rp2350 -p board-raspberrypi-pico2
devkit switch xiao
cargo clippy --release -p devkit-core -p driver-gpio-led -p driver-gpio-button -p arch-riscv -p arch-rv32imac -p driver-espressif -p soc-esp -p soc-esp32c6 -p board-generic-esp32c6 -p board-xiao-esp32c6
devkit switch tab5
cargo clippy --release -p devkit-core -p arch-riscv -p arch-rv32imafc -p driver-espressif -p driver-synopsys -p soc-esp -p soc-esp32p4 -p board-generic-esp32p4 -p board-m5stack-tab5
```

### Lock files

The bootloader of a SoC is built with `--locked`, so changing which crates depend
on which, or adding one, also takes an update of its `Cargo.lock`:

```sh
cargo generate-lockfile --offline --manifest-path crates/soc/rp2/boot/Cargo.toml
cargo generate-lockfile --offline --manifest-path crates/soc/esp/boot/Cargo.toml
```

Building `examples/hello` updates its own.

## Crates

| crate | |
|---|---|
| [`devkit`](crates/devkit/README.md) | what applications depend on: the crates below for the target, and `entry!` |
| [`devkit-core`](crates/core/README.md) | kernel, synchronization, executor, heap, time and the HAL, for any SoC |
| [`devkit-log`](crates/log/README.md) | logging |
| [`devkit-macros`](crates/macros/README.md) | attribute macros |
| [`devkit-boot`](crates/boot/README.md) | the part of bootloaders that is the same for all SoCs |
| [`devkit-nvs`](crates/nvs/README.md) | keys and values kept in a partition of the flash |
| [`arch-armv6m`](crates/arch/armv6m/README.md) | ARMv6-M: startup, interrupts, thread switching, atomics |
| [`arch-armv8m`](crates/arch/armv8m/README.md) | ARMv8-M Mainline with the FPU: startup, interrupts, thread switching, stack limits |
| [`arch-riscv`](crates/arch/riscv/README.md) | RISC-V: startup, traps, thread switching, for the crates of each ISA |
| [`arch-rv32imac`](crates/arch/rv32imac/README.md) | RV32IMAC |
| [`arch-rv32imafc`](crates/arch/rv32imafc/README.md) | RV32IMAFC |
| [`driver-raspberrypi`](crates/driver/ip/raspberrypi/README.md) | peripherals that Raspberry Pi designs and its SoCs share |
| [`driver-espressif`](crates/driver/ip/espressif/README.md) | peripherals that Espressif designs and its SoCs share |
| [`driver-arm`](crates/driver/ip/arm/README.md) | peripherals that Arm designs and SoC vendors license |
| [`driver-synopsys`](crates/driver/ip/synopsys/README.md) | peripherals of Synopsys' DesignWare that SoC vendors license |
| [`driver-gpio-led`](crates/driver/generic/gpio_led/README.md) | an LED on a pin |
| [`driver-gpio-button`](crates/driver/generic/gpio_button/README.md) | buttons on pins |
| [`soc-rp2`](crates/soc/rp2/README.md) | what Raspberry Pi's SoCs share beyond their peripherals: starting core 1, runners |
| [`soc-rp2-boot`](crates/soc/rp2/boot/README.md) | bootloader of Raspberry Pi's SoCs, with the RP2040's boot2 |
| [`soc-rp2040`](crates/soc/rp2040/README.md) | RP2040: registers, clocks, peripherals |
| [`soc-rp2350`](crates/soc/rp2350/README.md) | RP2350: registers, clocks, peripherals |
| [`soc-esp`](crates/soc/esp/README.md) | what Espressif's SoCs share beyond their peripherals: boot ROM calls, boot flash, runners |
| [`soc-esp-boot`](crates/soc/esp/boot/README.md) | bootloader of Espressif's SoCs |
| [`soc-esp32c6`](crates/soc/esp32c6/README.md) | ESP32-C6: registers, clocks, peripherals |
| [`soc-esp32p4`](crates/soc/esp32p4/README.md) | ESP32-P4: registers, clocks, peripherals |
| [`board-generic-rp2040`](crates/board/generic_rp2040/README.md) | an RP2040 with nothing else, the base of its boards |
| [`board-generic-rp2350`](crates/board/generic_rp2350/README.md) | an RP2350 with nothing else, the base of its boards |
| [`board-generic-esp32c6`](crates/board/generic_esp32c6/README.md) | an ESP32-C6 with nothing else, the base of its boards |
| [`board-generic-esp32p4`](crates/board/generic_esp32p4/README.md) | an ESP32-P4 with nothing else, the base of its boards |
| [`board-raspberrypi-pico`](crates/board/raspberrypi_pico/README.md) | Raspberry Pi Pico |
| [`board-raspberrypi-pico2`](crates/board/raspberrypi_pico2/README.md) | Raspberry Pi Pico 2 |
| [`board-xiao-esp32c6`](crates/board/xiao_esp32c6/README.md) | Seeed Studio XIAO ESP32C6 |
| [`board-m5stack-tab5`](crates/board/m5stack_tab5/README.md) | M5Stack Tab5 |

## Documentation

- [Architecture](docs/architecture.md) — the layers, what may depend on what,
  how an application starts, and how to add an arch, SoC, board or crate.
- [CLI](docs/cli.md) — `devkit.toml`, commands and runners.
- [Configuration](docs/configuration.md) — the TOML files of archs, SoCs and
  boards, and how settings reach the code and the linker.
- [Boot](docs/boot.md) — boot modes, the bootloader, the application image and
  the memory layout.
- [Partitions](docs/partitions.md) — the partitions of the flash, in
  `devkit.toml` and in code.
- [Code placement](docs/code-placement.md) — running functions from RAM with
  `#[code]`.
- [Toolchain](docs/toolchain.md) — the pinned Rust nightly, custom targets and
  how to update them.

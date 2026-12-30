# embedded-devkit
Common development environment for embedded devices

It replaces vendor SDKs with Rust crates of its own, from the bootloader and the
register definitions up to a preemptive kernel and an async executor. The
`devkit` CLI builds everything with rustc, from what each crate describes in
its `devkit.ncl`, and runs the result. Nix provides the tools.

| SoC | boards |
|---|---|
| [RP2040](crates/soc/rp2040/README.md) | [generic](crates/board/generic_rp2040/README.md), [Raspberry Pi Pico and Pico W](crates/board/raspberrypi_pico/README.md) |
| [RP2350](crates/soc/rp2350/README.md), Arm or RISC-V cores | [generic](crates/board/generic_rp2350/README.md), [Raspberry Pi Pico 2 and Pico 2 W](crates/board/raspberrypi_pico2/README.md) |
| [ESP32-C6](crates/soc/esp32c6/README.md) | [generic](crates/board/generic_esp32c6/README.md), [Seeed Studio XIAO ESP32C6](crates/board/xiao_esp32c6/README.md) |
| [ESP32-P4](crates/soc/esp32p4/README.md), revisions before 3 | [generic](crates/board/generic_esp32p4/README.md), [M5Stack Tab5](crates/board/m5stack_tab5/README.md) |
| [a virtual one](crates/soc/sim/README.md), in the [simulator](docs/simulator.md) | [generic](crates/board/generic_sim/README.md), [M5Stack Tab5](crates/board/m5stack_tab5/sim/README.md) |

## Use from another project

This is how it works for now, and may still change.

A project's `flake.nix` builds its devShell from the SoCs it targets. The shell
holds their Rust toolchains and host tools, Nickel and the `devkit` CLI.

```nix
inputs.embedded-devkit.url = "github:<owner>/embedded-devkit";

devShells.default = embedded-devkit.lib.mkShell {
  inherit system;
  socs = [ "rp2040" ];
  resources = false;   # whether crates have fonts or images: docs/resources.md
  packages = [ ];   # extra packages
};
```

The project's `devkit.ncl` names the application and its targets:

```nickel
fun devkit => devkit.app {
  name = "hello",
  default_target = "pico",
  targets = {
    pico = { board = "raspberrypi_pico" },
  },
}
```

The CLI finds embedded-devkit's crates through the devShell, so the flake input
is all that has to be updated. The application starts at the function that it
gives to `devkit::entry!`, in `src/main.rs`, as in
[`examples/hello`](examples/hello/src/main.rs). `devkit run` builds and starts
it. [The CLI](docs/cli.md) has the other commands, and
[configuration](docs/configuration.md) what else `devkit.ncl` can set.

`target/` and `rust-project.json` are generated; keep them out of git.

## Development

`nix develop`, or direnv with the `.envrc`, enters a devShell with the tools of
every SoC. In this repository, its `DEVKIT_SRC` is the working tree, so changes
to the crates and the CLI apply at once. Nix itself only sees files that git
tracks: `git add` new ones that it reads, such as `nix/platforms.nix`.

### Build and run

```sh
cd examples/hello
devkit build
devkit run
```

`examples/hello` uses the `swd` runner. The README of each SoC tells what its
runners need, and that of the board where the console is.

### Tests

The crates that do not depend on the hardware are tested on the host, each for
the `test_targets` in its `devkit.ncl`:

```sh
devkit test
devkit test devkit devkit_nvs
```

`devkit` has a platform and threads of its own on an OS, which the tests of all
crates run on. Its tests cover what the scheduler decides and the waiting of
locks, channels and executors, but not register switching or interrupts. Those of
RISC-V also run in the [simulator](docs/simulator.md), which has
[tests of its own](docs/simulator.md#tests); their timing takes a test on the
hardware.

Clippy checks the crates for a target, and on the host with their tests:

```sh
cd examples/hello
devkit clippy pico devkit soc_rp2040 board_raspberrypi_pico
devkit clippy --tests
```

What the CLI does has tests of its own, such as the rules of the evaluation of
`devkit.ncl`, when crates are built again and how `host.py` files are combined:

```sh
PYTHONPATH=tools python3 tools/devkit_cli/tests/test_build.py
PYTHONPATH=tools python3 tools/devkit_cli/tests/test_console.py
PYTHONPATH=tools python3 tools/devkit_cli/tests/test_evaluate.py
PYTHONPATH=tools python3 tools/devkit_cli/tests/test_host.py
PYTHONPATH=tools python3 tools/devkit_cli/tests/test_images.py
PYTHONPATH=tools python3 tools/devkit_cli/tests/test_project.py
PYTHONPATH=tools python3 tools/devkit_cli/tests/test_resources.py
PYTHONPATH=tools python3 tools/devkit_cli/tests/test_target.py
PYTHONPATH=tools python3 tools/devkit_cli/tests/test_terminal.py
```

## Crates

| crate | |
|---|---|
| [`devkit`](crates/devkit/README.md) | kernel, synchronization, executor, heap, time, logging, the console, the HAL and `entry!`, for any SoC |
| [`devkit_macros`](crates/macros/README.md) | attribute macros |
| [`devkit_boot`](crates/lib/boot/README.md) | the part of bootloaders that is the same for all SoCs |
| [`devkit_nvs`](crates/lib/nvs/README.md) | keys and values kept in a partition of the flash |
| [`devkit_net`](crates/lib/net/README.md) | an IPv4 network stack over the network interfaces of the devices, with sockets, DHCP and DNS |
| [`devkit_fs`](crates/lib/fs/README.md) | files on file systems that are mounted, with FAT and exFAT on block devices |
| [`devkit_gfx`](crates/lib/gfx/README.md) | 2D rendering into memory: shapes, text and images |
| [`devkit_compression`](crates/lib/compression/README.md) | streaming decompressors: DEFLATE and LZW |
| [`devkit_image`](crates/lib/image/README.md) | pictures decoded, resized, recolored and encoded a row at a time |
| [`devkit_audio`](crates/lib/audio/README.md) | PCM audio processed, mixed, resampled and played on audio devices, and decoders for AAC, MP3, Opus, FLAC and ALAC |
| [`media_engine`](crates/lib/media_engine/README.md) | hardware that transforms, blends, fills and decodes pictures in memory |
| [`devkit_ui`](crates/lib/ui/README.md) | user interfaces from components, with layout, touch, themes and transitions |
| [`devkit_harness`](crates/lib/harness/README.md) | commands of the console that touch the screen and reset the board, for scripts |
| [`unicode`](crates/lib/unicode/README.md) | properties of Unicode characters |
| [`devkit_usb`](crates/lib/usb/README.md) | USB on the ports of a board: a device stack with CDC ACM, and a host stack |
| [`arch_armv6m`](crates/arch/armv6m/README.md) | ARMv6-M: startup, interrupts, thread switching, atomics |
| [`arch_armv8m`](crates/arch/armv8m/README.md) | ARMv8-M Mainline with the FPU: startup, interrupts, thread switching, stack limits |
| [`arch_riscv`](crates/arch/riscv/README.md) | RISC-V: startup, traps, thread switching, for the crates of each ISA |
| [`arch_rv32imac`](crates/arch/rv32imac/README.md) | RV32IMAC |
| [`arch_rv32imafc`](crates/arch/rv32imafc/README.md) | RV32IMAFC |
| [`driver_raspberrypi`](crates/driver/ip/raspberrypi/README.md) | peripherals that Raspberry Pi designs and its SoCs share |
| [`driver_raspberrypi_macros`](crates/driver/ip/raspberrypi/macros/README.md) | the PIO assembler's macros |
| [`driver_espressif`](crates/driver/ip/espressif/README.md) | peripherals that Espressif designs and its SoCs share |
| [`driver_arm`](crates/driver/ip/arm/README.md) | peripherals that Arm designs and SoC vendors license |
| [`driver_synopsys`](crates/driver/ip/synopsys/README.md) | peripherals of Synopsys' DesignWare that SoC vendors license |
| [`driver_gpio_led`](crates/driver/generic/gpio_led/README.md) | an LED on a pin |
| [`driver_gpio_button`](crates/driver/generic/gpio_button/README.md) | buttons on pins |
| [`driver_sd_card`](crates/driver/generic/sd_card/README.md) | SD memory cards |
| [`driver_i2s_audio`](crates/driver/generic/i2s_audio/README.md) | audio codecs on I2S, with the speakers and jacks behind them |
| [`driver_sim_directory_fs`](crates/driver/sim/directory_fs/README.md) | the file system of cards of the simulator that are directories of the host |
| [`driver_sim_display`](crates/driver/sim/display/README.md) | the display of the simulator |
| [`driver_sim_sd_card`](crates/driver/sim/sd_card/README.md) | the slot for SD cards of the simulator |
| [`driver_sim_touch`](crates/driver/sim/touch/README.md) | the touch panel of the simulator |
| [`driver_sim_usb`](crates/driver/sim/usb/README.md) | the USB ports of the simulator |
| [`soc_rp2`](crates/soc/rp2/README.md) | what Raspberry Pi's SoCs share beyond their peripherals: starting core 1, runners |
| [`soc_rp2_boot`](crates/soc/rp2/boot/README.md) | bootloader of Raspberry Pi's SoCs, with the RP2040's boot2 |
| [`soc_rp2040`](crates/soc/rp2040/README.md) | RP2040: registers, clocks, peripherals |
| [`soc_rp2350`](crates/soc/rp2350/README.md) | RP2350: registers, clocks, peripherals |
| [`soc_esp`](crates/soc/esp/README.md) | what Espressif's SoCs share beyond their peripherals: boot ROM calls, boot flash, runners |
| [`soc_esp_boot`](crates/soc/esp/boot/README.md) | bootloader of Espressif's SoCs |
| [`soc_esp32c6`](crates/soc/esp32c6/README.md) | ESP32-C6: registers, clocks, peripherals |
| [`soc_esp32p4`](crates/soc/esp32p4/README.md) | ESP32-P4: registers, clocks, peripherals |
| [`soc_sim`](crates/soc/sim/README.md) | the virtual SoC of the simulator |
| [`board_generic_rp2040`](crates/board/generic_rp2040/README.md) | an RP2040 with nothing else, the base of its boards |
| [`board_generic_rp2350`](crates/board/generic_rp2350/README.md) | an RP2350 with nothing else, the base of its boards |
| [`board_generic_esp32c6`](crates/board/generic_esp32c6/README.md) | an ESP32-C6 with nothing else, the base of its boards |
| [`board_generic_esp32p4`](crates/board/generic_esp32p4/README.md) | an ESP32-P4 with nothing else, the base of its boards |
| [`board_generic_sim`](crates/board/generic_sim/README.md) | the virtual SoC with nothing else, the base of the boards in the simulator |
| [`board_raspberrypi_pico`](crates/board/raspberrypi_pico/README.md) | Raspberry Pi Pico and Pico W |
| [`board_raspberrypi_pico2`](crates/board/raspberrypi_pico2/README.md) | Raspberry Pi Pico 2 and Pico 2 W |
| [`board_xiao_esp32c6`](crates/board/xiao_esp32c6/README.md) | Seeed Studio XIAO ESP32C6 |
| [`board_m5stack_tab5`](crates/board/m5stack_tab5/README.md) | M5Stack Tab5 |
| [`board_m5stack_tab5_sim`](crates/board/m5stack_tab5/sim/README.md) | M5Stack Tab5 in the simulator |

## Documentation

- [Architecture](docs/architecture.md) — the layers, what may depend on what,
  how an application starts, and how to add an arch, SoC, board or crate.
- [CLI](docs/cli.md) — projects, commands, tests and runners.
- [Configuration](docs/configuration.md) — `devkit.ncl`: layers, settings, the
  fields of the target, and how they reach the code and the linker.
- [Boot](docs/boot.md) — boot modes, the bootloader, the application image and
  the memory layout.
- [Partitions](docs/partitions.md) — the partitions of the flash, in
  `devkit.ncl` and in code.
- [Resources](docs/resources.md) — fonts, icons and images made at build time.
- [Code placement](docs/code-placement.md) — running functions from RAM with
  `#[code]`.
- [Math](docs/math.md) — the functions of `f32`, how precise and how fast they
  are, and how to replace them for a CPU.
- [Console](docs/console.md) — logs, input and commands over the serial port, and
  the monitor.
- [Cockpit](docs/cockpit.md) — the window of a program on a board or in the
  simulator.
- [Simulator](docs/simulator.md) — running applications on the host, on a virtual
  SoC.
- [Toolchain](docs/toolchain.md) — the pinned Rust nightly, custom targets and
  how to update them.

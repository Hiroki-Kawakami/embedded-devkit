# soc_rp2

What Raspberry Pi's SoCs share beyond their peripherals: how the boot ROM
starts core 1, and the bootloader. The crates of each SoC,
[`soc_rp2040`](../rp2040/README.md) and [`soc_rp2350`](../rp2350/README.md),
use it with their addresses. Their peripherals are in
[`driver_raspberrypi`](../../driver/ip/raspberrypi/README.md); see
[the shared IPs](../../../docs/architecture.md#shared-ips).

| | |
|---|---|
| `launch_core1` | the boot ROM's protocol that starts core 1 at an entry point, with a stack and a vector table, or `mtvec` on RISC-V, over the FIFOs |
| `boot` | [the bootloader](boot/README.md) |

`launch_core1` expects core 1 to have just been reset, which the SoC does
through its power-on state machine, and leaves both FIFOs empty.

## Images

`devkit build` also makes `flash.uf2`, which holds everything
[to store in the flash](../../../docs/cli.md#images). It is copied to the drive
that a board in BOOTSEL mode is, or loaded with picotool. It consists of whole
sectors of 4 KB and leaves the others alone, such as an `nvs` partition without
an image. It is for one SoC, and on the RP2350 for one kind of cores.

## Runners

They are in `tools/devkit_cli/host/rp2.py`. The `host.py` of each SoC gives them
a `Chip`: OpenOCD's file for the chip and name of core 0, the addresses of the
watchdog and of the power-on state machine's reset selection, how the watchdog
is triggered, and the stack of the wait loop below. It also has the family of
the UF2 files, and makes the image of the bootloader. A SoC with more than one
kind of cores also selects the current core for OpenOCD, the cores that the next
reset starts, and the code of the wait loop.

| | `devkit flash` | `devkit run` |
|---|---|---|
| `usb` (default) | writes the flash with picotool | also reboots the board |
| `swd` | writes the flash with OpenOCD | also resets the chip; with `lrun`, loads the bootloader and the application to SRAM instead |

- **`usb`** needs the board in BOOTSEL mode, or a program on it with the reset
  interface of pico-sdk, such as the USB console of the generic boards. The
  first write reboots such a program into BOOTSEL mode, where `devkit flash`
  leaves the board. Otherwise, hold its BOOTSEL button while connecting it to
  USB. [`--port` or `--flash-port`](../../../docs/cli.md#devices) selects one of
  several boards; it cannot write through a UART.
  Its serial number is the same in BOOTSEL mode, though an RP2040, which has none
  of its own, shows one over USB there that all have in common: `--port` takes
  that of its flash, which `picotool info -a` lists as the flash ID. A board that
  runs a program cannot be written to while another is in BOOTSEL mode, nor an
  RP2040 by its number while an RP2350 is, as picotool would mix them up.
- **`swd`** works with any CMSIS-DAP adapter, such as a Pico with Raspberry Pi's
  debugprobe firmware, at 5 MHz. `--debugger` selects one of several. A board or
  a target can set another in
  [`host.debugger`](../../../docs/configuration.md#the-host). This is the only
  one that can run `lrun` without writing the application to the flash.

### How `swd` works

OpenOCD erases blocks of 64 KB. The runner therefore first reads the blocks that
it writes only partly, and writes back what it does not change. Otherwise,
erasing for one file could erase what was already written of another, or a data
partition without an image.

OpenOCD's `reset` leaves clocks and peripherals as the last program set them, so
`devkit run` resets everything but the oscillators through the watchdog. On the
RP2040, this interrupts the access that starts it. OpenOCD therefore prints a
failed memory write, which is expected. `devkit flash` leaves the cores halted
until the next reset.

For `lrun`, the boot ROM must not start what is in flash. It is told through the
watchdog's scratch registers to start an endless loop in SRAM, where the runner
halts it. A breakpoint on the reset would not work, as the reset clears it. The
runner then loads the bootloader, with the application's entry point in
`PRELOADED_ENTRY`, and the application, and starts the bootloader, which sets
up the clocks and the console before it starts the application. It sets only
core 0's PC and resumes: resuming at an address would start core 1 there too,
as OpenOCD resumes the cores of a group together.

If a chip is locked up, resetting it this way may fail. `reset halt` in OpenOCD
brings it back.

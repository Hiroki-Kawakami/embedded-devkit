# board_generic_rp2350

An [RP2350](../../soc/rp2350/README.md) in the QFN-60 package (RP2350A) with 4 MB
of flash and a 12 MHz crystal, as on the Raspberry Pi Pico 2, and nothing else.
It sets the size of the flash and `xosc_hz` for these, and the rest has the
defaults of the SoC. Boards with an RP2350 [extend](../../../docs/configuration.md)
it and use its crate.

| | |
|---|---|
| `init_bootloader` | for the bootloader: starts the console |
| `init_early` | for `entry!`, before the SoC: logs to the bootloader's console |
| `init` | for `entry!`, once the [device](../../devkit/docs/device.md) thread runs: registers the USB port, and moves the console to a serial device |
| `usb` | the console on the USB port ([USB](#usb)) |

## Settings

| setting | values | default | |
|---|---|---|---|
| `board.console` | `uart0`, `usb`, `none` | `uart0` | where logs and panics go; cfg `generic_rp2350_console` |

## Console

As [that of `generic_rp2040`](../generic_rp2040/README.md#console). With `uart0`:
UART0 at 115200 baud, 8N1, TX on GP0 and RX on GP1, with a buffer of 1 KB once
`init` has run. Applications get `InUse` for `Uart0`, GP0 and GP1.

## USB

As [that of `generic_rp2040`](../generic_rp2040/README.md#usb), with pico-sdk's
IDs for the RP2350 (`2e8a:0009`), the product string "RP2350" and
`soc_rp2350::chip_id()` as the serial number.

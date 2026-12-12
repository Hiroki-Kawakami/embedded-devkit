# board_xiao_esp32c6

Seeed Studio XIAO ESP32C6, with an [ESP32-C6](../../soc/esp32c6/README.md) that
has 4 MB of flash in its package, and a 40 MHz crystal. Its USB port is the SoC's
USB Serial/JTAG controller. It extends
[`generic_esp32c6`](../generic_esp32c6/README.md), with the size of the flash,
and `console` set to `usb`.

## Console

That of [`generic_esp32c6`](../generic_esp32c6/README.md#console). With `uart0`,
TX is on D6 (GPIO16) and RX on D7 (GPIO17).

## Pins

| | |
|---|---|
| GPIO15 | the yellow LED, lit while low |
| GPIO9 | the BOOT button, low while pressed; held at reset, the chip starts the boot ROM's download mode |
| GPIO3, GPIO14 | the antenna switch: GPIO3 low powers it, GPIO14 high selects the U.FL connector |
| GPIO12, GPIO13 | USB |

## Devices

`init` moves the console to a [device](../../devkit/docs/device.md) and registers:

| device | |
|---|---|
| `led` | the LED |
| `input` | the BOOT button, as `Usage::button(1)` |

Applications get `InUse` for GPIO15 and GPIO9. The other pins are used through
the SoC's crate.

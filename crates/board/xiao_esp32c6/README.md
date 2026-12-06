# board-xiao-esp32c6

Seeed Studio XIAO ESP32C6, with an [ESP32-C6](../../soc/esp32c6/README.md) that
has 4 MB of flash in its package, and a 40 MHz crystal. Its USB port is the SoC's
USB Serial/JTAG controller.

## Settings

| `config` | values | default | |
|---|---|---|---|
| `console` | `usb`, `uart0` | `usb` | where logs and panics go |

## Console

- **`usb`** is the serial port of the USB Serial/JTAG controller. While the host
  does not read, output is dropped after 50 ms, and until it reads again.
- **`uart0`** is UART0 at 115200 baud, 8N1: TX on D6 (GPIO16), RX on D7 (GPIO17).
  The grounds have to be connected as well.

The text goes into a buffer of 1 KB, which the interrupt empties. Threads wait
while it is full, one at a time, so that their lines are not mixed. Interrupt
handlers and code with interrupts off do not wait: while the buffer is full, they
move it to the FIFO themselves. On a panic or a fault, what is in the buffer comes
out first, then the report.

The console keeps the port. Applications get `InUse` for its interrupt, and with
`uart0` for `Uart0`, GPIO16 and GPIO17.

## Pins

| | |
|---|---|
| GPIO15 | the yellow LED, lit while low |
| GPIO9 | the BOOT button, low while pressed; held at reset, the chip starts the boot ROM's download mode |
| GPIO3, GPIO14 | the antenna switch: GPIO3 low powers it, GPIO14 high selects the U.FL connector |
| GPIO12, GPIO13 | USB |

## Devices

`init` starts the [device](../../core/docs/device.md) thread and registers:

| device | |
|---|---|
| `led` | the LED |
| `input` | the BOOT button, as `Usage::button(1)` |

Applications get `InUse` for GPIO15 and GPIO9. The other pins are used through
the SoC's crate.

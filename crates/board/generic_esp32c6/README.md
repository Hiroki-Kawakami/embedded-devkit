# board_generic_esp32c6

An [ESP32-C6](../../soc/esp32c6/README.md) with 2 MB of flash and a 40 MHz
crystal, and nothing else, with the defaults of ESP-IDF. Boards with an ESP32-C6
[extend](../../../docs/configuration.md) it and use its crate.

| | |
|---|---|
| `init_bootloader` | for the bootloader: starts the console |
| `init_early` | for `entry!`, before the SoC: logs to the bootloader's console |
| `init` | for `entry!`, once the [device](../../devkit/docs/device.md) thread runs: moves the console to a serial device, and registers the radio with the SoC's `soc.wireless` |

## Settings

| setting | values | default | |
|---|---|---|---|
| `board.console` | `usb`, `uart0` | `uart0` | where logs and panics go; cfg `generic_esp32c6_console` |

## Wireless

With the SoC's `soc.wireless`, `init` registers its
[Wi-Fi MAC](../../soc/esp32c6/README.md#wi-fi) with
[`devkit_ieee80211`](../../lib/ieee80211/README.md) as the `wireless` device, and
its station as a network interface. Random bytes come from the modem's
generator. Without it, nothing of the radio is linked in.

## Console

- **`usb`** is the serial port of the USB Serial/JTAG controller. While the host
  does not read, output is dropped after 50 ms, and until it reads again.
- **`uart0`** is UART0 at 115200 baud, 8N1: TX on GPIO16, RX on GPIO17. The
  grounds have to be connected as well.

What goes over it is that of [the console](../../../docs/console.md).

The bootloader starts the port, without owning it, and writes to it by polling,
as the application does until `init`. That takes the port, once what is
in its FIFO is sent, and registers it as a serial device with a buffer of 1 KB
to the host and one of 256 bytes from it, which the interrupt empties and fills.
Threads wait while there is no room, one at a time, so that their lines are not
mixed. Interrupt handlers and code with interrupts off do not wait: what does not
fit is dropped. On a panic or a fault, what is in the buffer comes out first,
then the report.

Once the devices start, the console keeps the port. Applications get `InUse` for
its interrupt, and with `uart0` for `Uart0`, GPIO16 and GPIO17.

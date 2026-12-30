# board_generic_esp32p4

An [ESP32-P4](../../soc/esp32p4/README.md) with 2 MB of flash and a 40 MHz
crystal, and nothing else, with the defaults of ESP-IDF. Boards with an ESP32-P4
[extend](../../../docs/configuration.md) it and use its crate.

| | |
|---|---|
| `init_bootloader` | for the bootloader: starts the console |
| `init_early` | for `entry!`, before the SoC: logs to the bootloader's console |
| `init` | for `entry!`, once the [device](../../devkit/docs/device.md) thread runs: moves the console to a serial device, and registers the USB port |

## Settings

| setting | values | default | |
|---|---|---|---|
| `board.console` | `usb`, `uart0` | `uart0` | where logs and panics go; cfg `generic_esp32p4_console` |
| `board.usb_pins` | `gpio24_25`, `gpio26_27` | `gpio26_27` | where the connector of [the USB device](#usb-device) is; cfg `generic_esp32p4_usb_pins` |

## Console

- **`usb`** is the serial port of the USB Serial/JTAG controller. While the host
  does not read, output is dropped after 50 ms, and until it reads again.
- **`uart0`** is UART0 at 115200 baud, 8N1: TX on GPIO37, RX on GPIO38. The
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
its interrupt, and with `uart0` for `Uart0`, GPIO37 and GPIO38.

## USB device

The [USB port](../../devkit/docs/device.md#usb-ports) is that of the full-speed
[USB OTG controller](../../soc/esp32p4/README.md#usb-otg), for an application's
own functions with [`devkit_usb`](../../lib/usb/README.md):

```rust
let port = UsbPort::first().unwrap();
let mut device = devkit_usb::device::Device::new(port.device()?);
device.info_mut().product = String::from("Thing");
devkit_usb::cdc::device::add_console(&mut device, Buffers { tx: 4096, rx: 256 })?;
device.add(MyFunction::new())?;
let running = device.start()?;
```

Its `DeviceInfo` has Espressif's vendor ID (`303a:4001`), the strings "Espressif"
and "ESP32-P4", and the MAC address as the serial number.
`cdc::device::add_console` is for logs: without it, and with
`console = "usb"` on a connector that the device takes, nothing reaches the host
while the device runs. With it, the CDC ACM is the console from then on, also
after `stop`; a panic is not reported there. `devkit` does not find that port by
itself: name it with `--console-port`.

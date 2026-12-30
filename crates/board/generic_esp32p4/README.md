# board_generic_esp32p4

An [ESP32-P4](../../soc/esp32p4/README.md) with 2 MB of flash and a 40 MHz
crystal, and nothing else, with the defaults of ESP-IDF. Boards with an ESP32-P4
[extend](../../../docs/configuration.md) it and use its crate.

| | |
|---|---|
| `init_bootloader` | for the bootloader: starts the console |
| `init_early` | for `entry!`, before the SoC: logs to the bootloader's console |
| `init` | for `entry!`, once the [device](../../devkit/docs/device.md) thread runs: moves the console to a serial device, and registers the USB ports |
| `usb::set_full_speed_supply`, `usb::set_high_speed_supply` | for the `init` of a board that can switch the 5 V of [a USB port](#usb) |

## Settings

| setting | values | default | |
|---|---|---|---|
| `board.console` | `usb`, `uart0` | `uart0` | where logs and panics go; cfg `generic_esp32p4_console` |
| `board.usb_pins` | `gpio24_25`, `gpio26_27` | `gpio26_27` | where the connector of [the full-speed USB port](#usb) is; cfg `generic_esp32p4_usb_pins` |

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

## USB

Each [USB OTG controller](../../soc/esp32p4/README.md#usb-otg) has a
[USB port](../../devkit/docs/device.md#usb-ports), the full-speed one first. Both
can be a device or a host, whichever an application takes, with
[`devkit_usb`](../../lib/usb/README.md). They are told apart by their speed:

```rust
let port = UsbPort::find(|info| info.host.as_ref().is_some_and(|host| host.speed == Speed::High)).next().unwrap();
let host = devkit_usb::host::Host::start(port.host()?)?;
```

The 5 V for the devices at a host are up to the board. One that can switch them
gives the pin to `usb::set_full_speed_supply` or `usb::set_high_speed_supply`,
which has it high from the start of the host to its stop, and never for a device.
Without it, the host runs all the same, for devices that are powered otherwise.

A device has an application's own functions:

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

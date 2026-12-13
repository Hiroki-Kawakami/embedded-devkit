# board_generic_rp2040

An [RP2040](../../soc/rp2040/README.md) with 2 MB of W25Q flash and a 12 MHz
crystal, as on the Raspberry Pi Pico, and nothing else. It sets `flash_type` and
`xosc_hz` for these, and the rest has the defaults of the SoC. Boards with an
RP2040 [extend](../../../docs/configuration.md) it and use its crate.

| | |
|---|---|
| `init_bootloader` | for the bootloader: starts the console |
| `init_early` | for `entry!`, before the SoC: logs to the bootloader's console |
| `init` | for `entry!`, once the [device](../../devkit/docs/device.md) thread runs: moves the console to a serial device |
| `usb` | the USB device, and the console on it ([USB](#usb)) |

## Settings

| setting | values | default | |
|---|---|---|---|
| `board.console` | `uart0`, `usb`, `none` | `uart0` | where logs and panics go; cfg `generic_rp2040_console` |

## Console

- **`uart0`** is UART0 at 115200 baud, 8N1, TX on GP0 and RX on GP1. The grounds
  have to be connected as well. Nothing is received on the console yet.
- **`usb`** is a CDC ACM serial port of the USB device, which `init` starts as
  [below](#usb). Logs from before, and panics, are not sent.
- **`none`** starts nothing. An application can start the USB console itself,
  with a device of its own.

With `uart0`, the bootloader starts the UART without owning it, and writes to it
by polling, as the application does until `init`. That takes the UART, once what
is in its FIFO is transmitted, and registers it as a serial device with a buffer
of 1 KB, which the UART's interrupt empties on the core that set up the board. A
line of about 70 characters took 94 µs to log, where transmitting it takes about
6 ms. Threads wait while the buffer is full, and one at a time, so that their
lines are not mixed.

Interrupt handlers and code with interrupts off log, too, but do not wait: while
the buffer is full, they move it to the UART themselves. Their text can come in
the middle of a thread's line.

On a panic or a fault, what is in the buffer comes out first, then the report. If
another core keeps the lock of the buffer, as one stuck in a critical section
does, the buffer is taken without it, once it stops changing. Then a few bytes
can be wrong.

Once the devices start, the console keeps the UART. Applications get `InUse` for
`Uart0`, GP0 and GP1.

## USB

```rust
let mut device = board::usb::device()?;
device.info_mut().product = String::from("Thing");
board::usb::add_console(&mut device)?;
device.add(MyFunction::new())?;
let running = device.start(&usb_device::Config::default())?;
```

`usb::device()` is a [`usb_device`](../../usb_device/README.md) device on the
USB controller, with pico-sdk's vendor and product IDs (`2e8a:000a`), which
picotool looks for, and the strings "Raspberry Pi" and "RP2040".
`usb::add_console(&mut device)` adds a CDC ACM function with a buffer of 1 KB
to the host, and `usb::ResetInterface`, and logs to the CDC ACM from then on.
With `console = "usb"`, `init` does just that and starts the device; with
`none`, an application does, with functions of its own, in `main`. Calling it
with another console panics.

The console's output is dropped while the host has not configured the device,
and after waiting 50 ms for room while the host does not read, as when no
program has the port open, until it reads again. Nothing is received on it.

`ResetInterface` is pico-sdk's vendor interface that reboots the chip: into
BOOTSEL mode, without the boot ROM's interfaces that the request's value sets,
or into the program in flash, 10 ms after the request. With it, the `usb`
[runner](../../soc/rp2/README.md#runners) writes the flash without the BOOTSEL
button. A program that does not run it, or is stuck, needs the button again.

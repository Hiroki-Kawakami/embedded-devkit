# board_raspberrypi_pico2

Raspberry Pi Pico 2, with an [RP2350A](../../soc/rp2350/README.md), 4 MB of
flash and a 12 MHz crystal. It extends [`generic_rp2350`](../generic_rp2350/README.md),
which has these, and its console.

## Console

That of [`generic_rp2350`](../generic_rp2350/README.md#console), whose `usb`
module this crate exports. On UART0:

| | Pico 2 | Pico as a debugprobe |
|---|---|---|
| target to host | GP0 (TX) | GP5 (RX) |
| host to target | GP1 (RX) | GP4 (TX) |

The UART of a debugprobe is a USB serial port on the host.

## Devices

`init` moves the console to a [device](../../devkit/docs/device.md) and registers the LED
on GP25 as a `led` device. Applications get `InUse` for GP25. Other pins are
used through the SoC's crate.

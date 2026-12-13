# board_raspberrypi_pico

Raspberry Pi Pico, with an [RP2040](../../soc/rp2040/README.md), 2 MB of W25Q flash
and a 12 MHz crystal. It extends [`generic_rp2040`](../generic_rp2040/README.md),
which has these, and its console.

## Console

That of [`generic_rp2040`](../generic_rp2040/README.md#console), whose `usb`
module this crate exports. On UART0:

| | Pico | Pico as a debugprobe |
|---|---|---|
| target to host | GP0 (TX) | GP5 (RX) |
| host to target | GP1 (RX) | GP4 (TX) |

The UART of a debugprobe is a USB serial port on the host.

## Devices

`init` moves the console to a [device](../../devkit/docs/device.md) and registers the LED
on GP25 as a `led` device. Applications get `InUse` for GP25. Other pins are
used through the SoC's crate.

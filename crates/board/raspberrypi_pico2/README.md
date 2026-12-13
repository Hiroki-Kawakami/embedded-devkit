# board_raspberrypi_pico2

Raspberry Pi Pico 2, with an [RP2350A](../../soc/rp2350/README.md), 4 MB of
flash and a 12 MHz crystal, and Pico 2 W, which adds a CYW43439 for Wi-Fi. It
extends [`generic_rp2350`](../generic_rp2350/README.md), which has these, and
its console.

| setting | values | default | |
|---|---|---|---|
| `board_raspberrypi_pico2.wireless` | `true`, `false` | `false` | a Pico 2 W; cfg `raspberrypi_pico2_wireless` |

```nickel
targets = {
  pico2_w = { board = "raspberrypi_pico2", config.board_raspberrypi_pico2.wireless = true },
},
```

The two are told apart by the setting only, as
[the Pico and the Pico W](../raspberrypi_pico/README.md) are.

## Console

That of [`generic_rp2350`](../generic_rp2350/README.md#console), whose `usb`
module this crate exports. On UART0:

| | Pico 2 | Pico as a debugprobe |
|---|---|---|
| target to host | GP0 (TX) | GP5 (RX) |
| host to target | GP1 (RX) | GP4 (TX) |

The UART of a debugprobe is a USB serial port on the host.

## Devices

`init` moves the console to a [device](../../devkit/docs/device.md) and
registers the LED as a `led` device. Other pins are used through the SoC's
crate.

On a Pico 2, the LED is on GP25, for which applications get `InUse`.

On a Pico 2 W, the CYW43439 is wired, set up and registered as on
[the Pico W](../raspberrypi_pico/README.md#devices), with the LED on its GPIO 0:
GP23 powers it, GP24 is data and interrupt, GP25 chip select and GP29 clock.
Its `HalfDuplexSpi` runs at a sixth of clk_sys, 25 MHz by default.

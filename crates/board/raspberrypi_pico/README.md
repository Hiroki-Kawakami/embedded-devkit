# board_raspberrypi_pico

Raspberry Pi Pico, with an [RP2040](../../soc/rp2040/README.md), 2 MB of W25Q flash
and a 12 MHz crystal, and Pico W, which adds a CYW43439 for Wi-Fi. It extends
[`generic_rp2040`](../generic_rp2040/README.md), which has these, and its console.

| setting | values | default | |
|---|---|---|---|
| `board_raspberrypi_pico.wireless` | `true`, `false` | `false` | a Pico W; cfg `raspberrypi_pico_wireless` |

```nickel
targets = {
  pico_w = { board = "raspberrypi_pico", config.board_raspberrypi_pico.wireless = true },
},
```

The two are told apart by the setting only: probing for the CYW43439 on a Pico
would drive GP24, which senses VBUS there, and GP29.

## Console

That of [`generic_rp2040`](../generic_rp2040/README.md#console), whose `usb`
module this crate exports. On UART0:

| | Pico | Pico as a debugprobe |
|---|---|---|
| target to host | GP0 (TX) | GP5 (RX) |
| host to target | GP1 (RX) | GP4 (TX) |

The UART of a debugprobe is a USB serial port on the host.

## Devices

`init` moves the console to a [device](../../devkit/docs/device.md) and
registers the LED as a `led` device. Other pins are used through the SoC's
crate.

On a Pico, the LED is on GP25, for which applications get `InUse`.

On a Pico W, the LED is on GPIO 0 of the CYW43439, which `init` also registers
as a wireless device with its station's network interface. The CYW43439 is
[`driver_cyw43`](../../driver/device/cyw43/README.md), with this board's NVRAM,
on the SoC's `HalfDuplexSpi` at a sixth of clk_sys, about 20.8 MHz by default:

| | |
|---|---|
| GP23 | power, high to turn it on |
| GP24 | data, and its interrupt between transactions |
| GP25 | chip select |
| GP29 | clock |

Applications get `InUse` for these pins, and a PIO state machine is taken.
`init` returns before the chip is up, which takes about a second; the LED and
Wi-Fi wait for it.

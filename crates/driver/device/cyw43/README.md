# driver_cyw43

The CYW43439, a Wi-Fi and Bluetooth chip, on gSPI, as a
[wireless device](../../../devkit/docs/device.md#wireless) with the
[network interface](../../../devkit/docs/device.md#network-interfaces) of its
station, and its GPIOs as outputs. Bluetooth is not here yet.

```rust
let firmware = Firmware { wifi: CYW43439_WIFI, clm: CYW43439_CLM, nvram: NVRAM };
let cyw43 = Cyw43::new(spi, power, irq, firmware)?;
Led::register(GpioLed::new(cyw43.gpio(0)?, false));
let station = Netif::register(cyw43.station());
Wireless::register(cyw43.with_station(station.id()));
```

`new` takes the gSPI device, an `spi::Device` of [the HAL](../../../devkit/README.md#hal)
in mode 0 with its chip select, the pin that powers the chip while high, and a
pin that can wait for the chip's interrupt, which is high while the chip has
something for the host. On a bus with a single data line, that is the data
line, read between transactions. The NVRAM, the settings of the board's radio,
comes from the board; the firmware of the WLAN core, Infineon's 7.95.61, and
its country locale matrix are in `firmware/`, under
[their own license](firmware/LICENSE).

The bus runs in the chip's high-speed mode, in which the chip changes data
right after the rising edge. A `spi::Bus` works with it if it samples as the
clock rises and, while it waits, holds the clock low, as the PIO's
`HalfDuplexSpi` does; one that samples later, or waits with the clock high,
reads the next bit instead.

`new` starts a thread that brings the chip up at once: it powers it up with the
data line low, which selects gSPI, sets the bus to 32-bit words in high-speed
mode, loads the firmware and the NVRAM into the chip's RAM, reads the start,
the middle and the end of the firmware back, starts the WLAN core, loads the
country locale matrix and sets the worldwide country. That takes about a
second; what is asked of the chip meanwhile waits. If it fails, it is logged,
and all that is asked fails with the error.

The station is the only mode, on 2.4 GHz. `start` brings the radio up and
`stop` down. `connect` scans for the network first, which tells what joining it
takes: open, or WPA, WPA2 or WPA3 personal, with WPA3 where the network offers
it; a network that is not found is reported as `NotFound`. With a BSSID or a
channel, it joins that access point. The link is up once the chip joined and,
on a secure network, its supplicant has the keys.

Of `Cyw43` itself, through `downcast_ref`:

| | |
|---|---|
| `firmware_version()` | the version line of the firmware |

## Thread

A thread owns the bus. The setting `cyw43.thread` is its
[stack, priority and core](../../../../docs/configuration.md#threads), by default
8192 bytes and priority 20. It sends ioctls, one at a time, and
frames as the chip gives credit for them, and otherwise waits for the
interrupt, then reads every packet that the status after each transaction
tells of: answers to the ioctl, events, and frames, which go up copied into
memory of their own. `transmit` queues up to 8 frames, and fails with `Busy`
while the queue is full until the receiver hears `transmit_ready`, and with
`Down` while the station is not connected. An ioctl that the chip does not
answer in 5 s is `Timeout`; one that it refuses is `Bus`, logged with its
status.

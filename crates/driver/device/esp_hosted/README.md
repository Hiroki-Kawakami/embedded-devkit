# driver_esp_hosted

A Wi-Fi coprocessor that speaks esp-hosted 2.12 over SDIO, as a
[wireless device](../../../devkit/docs/device.md#wireless) and the
[network interface](../../../devkit/docs/device.md#network-interfaces) of its
station. It works with the stock esp-hosted firmware of an ESP32-C6, and with
firmware compatible with it. The host is an SD bus of [the HAL](../../../devkit/README.md#hal).

```rust
let hosted = EspHosted::new(&host, slot, reset);
let station = Netif::register(hosted.station());
Wireless::register(hosted.with_station(station.id()));
```

`new` takes the shared host, the `Config` of the coprocessor's slot, and the pin
that holds it in reset while low. Nothing reaches the coprocessor until its
Wi-Fi starts: `start` resets it, brings the card up with four data lines at the
frequency of the slot, and waits for the event that tells it is up, three times
at most. The station is the only mode; scans, joining by WPA2 or WPA3 personal
or open, RSSI and power saving are RPCs.

Of `EspHosted` itself, through `downcast_ref`:

| | |
|---|---|
| `firmware_version()` | major, minor and patch of the coprocessor's firmware |
| `set_log_forwarding(enable)` | the coprocessor's log on the console, line by line, if its firmware has the extension |

## Link

Two threads run the link. The setting `esp_hosted.thread` is the
[stack, priority and core](../../../../docs/configuration.md#threads) of each, by
default 8192 bytes and priority 20. One sends what is queued, control
packets (RPCs and the link's own events) first, each lane with buffers of its
own in internal memory: 4 for control and 8 for data. It sends only while the
coprocessor has buffers to receive them, which it polls for every 300 µs, and
leaves the last two of them to control packets. With the coprocessor's
extension, it puts several packets into one transfer.

The other waits for the card's interrupt and reads what the coprocessor has, up
to 32 KB in one transfer, into one of 4 buffers in PSRAM. Station frames go up
still in that buffer, which is read into again once they are all dropped; while
all are kept, a spare is read into and its frames are copied.

`transmit` takes a buffer if there is one, and fails with `Busy` otherwise
until the receiver hears `transmit_ready`; it fails with `Down` while the
station is not connected.

## RPCs

The messages are generated once from the names and numbers of
`esp_hosted_rpc.proto` of esp-hosted 2.12, in `src/proto/`, and committed; only
the types a program uses are linked in. One request is in flight at a time, and
a response that is not to it is dropped. A response that does not come in 5 s,
or 30 s for a scan, is `Timeout`; a status that is not 0 is `Bus`, logged with
its `esp_err_t`.

# driver_sd_card

SD memory cards in a slot of an `sdmmc::Host` of the HAL, as a
[block device](../../../devkit/docs/device.md#block-devices): SDSC, SDHC and
SDXC, by the SD Physical Layer Specification. SDUC and eMMC are not supported.

```rust
let config = sdmmc::Config { slot: 0, width: Width::Four, frequency_hz: 40_000_000 };
BlockDevice::register(SdCard::new(&host, config));
```

`config` has the most that the slot can do. A card starts on one data line at
400 kHz, and goes to four lines if it has them, and above 25 MHz, up to 50 MHz,
with high speed. If it fails to read there, it runs at 25 MHz. UHS-I is not
supported.

## Finding the card

`new` asks for a card every second: it tries to start one while there is none,
and asks the one there is for its status. A card that is swapped within that
second does not answer, so it counts as another. With a detection pin, `with_detect(pin,
active_high)`, it waits for the pin instead, and starts a card 50 ms after the
pin tells of it. Either way, an operation that fails looks whether the card is
still there, and returns `Removed` if not.

## Transfers

Blocks go in as few commands as the host's `max_len` allows. The host is locked
for one such part at a time, so that other slots get their turn in between, and
is free while the card programs what was written: the driver asks for its status
every 300 µs, for up to 1 s. A card may also pause amid a write of several
blocks, for tens of milliseconds or more, which holds the host. Errors on the bus are tried again twice. After an
operation that was dropped or failed, the next one stops what the card was
doing first.

The blocks are always of 512 bytes. A card whose CSD has a write protection bit
set is read-only; the switch on the side of a card is not read.

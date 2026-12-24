# driver_mipi_dsi_display

A panel on a MIPI DSI host of [the HAL](../../../devkit/README.md#hal) in video
mode, as a [display](../../../devkit/docs/device.md#display) of one layer that
covers the screen, in RGB565 or BGR888.

```rust
let display = MipiDsiDisplay::new(dsi, panel).with_brightness(backlight);
Display::register(display);
```

A driver of a panel implements `Panel`: its size, pixels per inch and formats,
the link and timing for a format, and `init`, which sets the panel up over the
link after a reset, for a format. Brightness is `Unsupported` unless
`with_brightness` gives a `Brightness`. `with_mount` tells how the panel is on
the body of the board.

- **Buffers** are rows without gaps, aligned to 64 bytes, of a multiple of 8
  bytes, from memory that is `DMA`.
- **`start`** opens the link at the panel's rate, sets the panel up, and streams
  layer 0's buffer. **`stop`** closes the link.
- **`present`**, and **`configure`** with a buffer of the same format, change
  the address that the next frames come from. A buffer of another format sets
  the panel up again, with the brightness at 0 meanwhile, as the hosts so far
  cannot change the format of what they stream.

# driver_st712x

ST7121 and ST7123, controllers of MIPI DSI panels with touch, as `Panel`s of
[`driver_mipi_dsi_display`](../../generic/mipi_dsi_display/README.md), with the
setup and timing of the 720x1280 modules of the M5Stack Tab5, and their touch.

| | pixel clock | setting up |
|---|---|---|
| `St7121` | 77 MHz | about 1 s, of which 0.8 s after display on |
| `St7123` | 74 MHz | about 0.3 s |

Both take RGB565 and RGB888 as each packet of video comes, without a command, on
two lanes at 965 Mb/s.

## Touch

`St712xTouch` is the touch panel, as a
[touch device](../../../devkit/docs/device.md#surfaces), at `ADDRESS` (0x55), up to
100 kHz.

```rust
Input::register(St712xTouch::new(device, mapping).await?.with_interrupt(int))?;
```

`new` reads the size and the number of fingers from the chip. With
`with_interrupt(pin)`, it reads the chip only when INT falls; without, every
`POLL_PERIOD` (10 ms), with `sleep_aligned` while nothing touches. The chip
gives fingers no IDs: each takes that of the finger of the last sample nearest
to it, where that was or would be by its motion, or a new one. New IDs go round
from 0 to below the number of fingers, past those in use, and start from 0 again
once no finger touches.

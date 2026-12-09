# driver-st712x

ST7121 and ST7123, controllers of MIPI DSI panels with touch, as `Panel`s of
[`driver-mipi-dsi-display`](../../generic/mipi_dsi_display/README.md), with the
setup and timing of the 720x1280 modules of the M5Stack Tab5. Their touch is not
supported yet.

| | pixel clock | setting up |
|---|---|---|
| `St7121` | 77 MHz | about 1 s, of which 0.8 s after display on |
| `St7123` | 74 MHz | about 0.3 s |

Both take RGB565 and RGB888 as each packet of video comes, without a command, on
two lanes at 965 Mb/s.

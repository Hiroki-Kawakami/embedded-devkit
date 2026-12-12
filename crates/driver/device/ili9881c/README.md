# driver_ili9881c

ILI9881C, a controller of MIPI DSI panels, as a `Panel` of
[`driver_mipi_dsi_display`](../../generic/mipi_dsi_display/README.md), with the
setup and timing of the 720x1280 module of the M5Stack Tab5.

The panel takes RGB565 and RGB888, which it is told with COLMOD, so changing the
format sets it up again. Two lanes run at 800 Mb/s for RGB565 and 870 Mb/s for
RGB888, at a pixel clock of 75 MHz. Setting it up takes about 190 ms.

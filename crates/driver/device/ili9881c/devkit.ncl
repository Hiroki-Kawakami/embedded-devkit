fun devkit => devkit.crate {
  name = "driver_ili9881c",
  dependencies = ["devkit", "driver_mipi_dsi_display"],
}

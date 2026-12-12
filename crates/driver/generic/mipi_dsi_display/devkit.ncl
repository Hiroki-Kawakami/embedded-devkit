fun devkit => devkit.crate {
  name = "driver_mipi_dsi_display",
  dependencies = ["devkit"],
  test_targets = { host = {} },
}

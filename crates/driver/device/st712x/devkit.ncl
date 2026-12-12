fun devkit => devkit.crate {
  name = "driver_st712x",
  dependencies = ["devkit", "driver_mipi_dsi_display"],
  test_targets = { host = {} },
}

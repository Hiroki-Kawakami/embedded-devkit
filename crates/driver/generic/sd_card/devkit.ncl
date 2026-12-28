fun devkit => devkit.crate {
  name = "driver_sd_card",
  dependencies = ["devkit"],
  test_targets = { host = {} },
}

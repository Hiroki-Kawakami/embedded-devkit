fun devkit => devkit.crate {
  name = "driver_synopsys",
  dependencies = ["devkit"],
  test_targets = { host = {} },
}

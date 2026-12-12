fun devkit => devkit.crate {
  name = "driver_gt911",
  dependencies = ["devkit"],
  test_targets = { host = {} },
}

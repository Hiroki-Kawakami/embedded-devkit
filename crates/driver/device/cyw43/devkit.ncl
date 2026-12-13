fun devkit => devkit.crate {
  name = "driver_cyw43",
  dependencies = ["devkit"],
  test_targets = { host = {} },
}

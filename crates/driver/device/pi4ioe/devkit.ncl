fun devkit => devkit.crate {
  name = "driver_pi4ioe",
  dependencies = ["devkit"],
  test_targets = { host = {} },
}

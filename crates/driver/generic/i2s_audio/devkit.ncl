fun devkit => devkit.crate {
  name = "driver_i2s_audio",
  dependencies = ["devkit"],
  test_targets = { host = {} },
}

fun devkit => devkit.crate {
  name = "driver_es7210",
  dependencies = ["devkit", "driver_i2s_audio"],
  test_targets = { host = {} },
}

fun devkit => devkit.crate {
  name = "driver_es8388",
  dependencies = ["devkit", "driver_i2s_audio"],
  test_targets = { host = {} },
}

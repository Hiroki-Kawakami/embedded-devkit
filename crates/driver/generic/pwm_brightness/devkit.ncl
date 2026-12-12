fun devkit => devkit.crate {
  name = "driver_pwm_brightness",
  dependencies = ["devkit"],
  test_targets = { host = {} },
}

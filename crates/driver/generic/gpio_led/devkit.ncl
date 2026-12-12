fun devkit => devkit.crate {
  name = "driver_gpio_led",
  dependencies = ["devkit"],
  test_targets = { host = {} },
}

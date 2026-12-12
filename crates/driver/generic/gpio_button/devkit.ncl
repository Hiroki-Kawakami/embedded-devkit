fun devkit => devkit.crate {
  name = "driver_gpio_button",
  dependencies = ["devkit"],
  test_targets = { host = {} },
}

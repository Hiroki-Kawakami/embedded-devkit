fun devkit => devkit.crate {
  name = "driver_cyw43",
  dependencies = ["devkit"],
  test_targets = { host = {} },
  options.cyw43.thread = devkit.thread { stack_size = 8192, priority = 20 },
}

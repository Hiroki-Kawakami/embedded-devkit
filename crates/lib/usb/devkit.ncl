fun devkit => devkit.crate {
  name = "devkit_usb",
  dependencies = ["devkit"],
  test_targets = { host = {} },
  options.usb = {
    device_thread = devkit.thread { stack_size = 4096, priority = 6 },
    host_thread = devkit.thread { stack_size = 4096, priority = 6 },
  },
}

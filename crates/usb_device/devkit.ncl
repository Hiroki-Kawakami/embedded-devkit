fun devkit => devkit.crate {
  name = "usb_device",
  dependencies = ["devkit"],
  test_targets = { host = {} },
  options.usb_device.thread = devkit.thread { stack_size = 4096, priority = 6 },
}

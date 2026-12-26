fun devkit => devkit.crate {
  name = "usb_device",
  dependencies = ["devkit"],
  test_targets = { host = {} },
  options.usb_device.stack_size = devkit.int { range = [2048, 1048576], default = 4096 },
}

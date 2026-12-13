fun devkit => devkit.crate {
  name = "usb_device",
  dependencies = ["devkit"],
  test_targets = { host = {} },
}

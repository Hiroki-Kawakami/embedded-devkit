fun devkit => devkit.crate {
  name = "devkit_net",
  dependencies = ["devkit", "devkit_crypto"],
  test_targets = { host = {} },
  options.net.thread = devkit.thread { stack_size = 8192, priority = 5 },
}

fun devkit => devkit.crate {
  name = "devkit_net",
  dependencies = ["devkit", "devkit_crypto"],
  test_targets = { host = {} },
  options.net.stack_size = devkit.int { range = [2048, 1048576], default = 8192 },
}

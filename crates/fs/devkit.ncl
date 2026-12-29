fun devkit => devkit.crate {
  name = "devkit_fs",
  dependencies = ["devkit"],
  test_targets = { host = {} },
  options.fs.thread = devkit.thread { stack_size = 4096, priority = 5 },
}

fun devkit => devkit.crate {
  name = "devkit_fs",
  dependencies = ["devkit"],
  test_targets = { host = {} },
}

fun devkit => devkit.crate {
  name = "devkit_compression",
  dependencies = ["devkit"],
  test_targets = { host = {} },
}

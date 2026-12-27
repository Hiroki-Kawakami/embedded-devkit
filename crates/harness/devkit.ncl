fun devkit => devkit.crate {
  name = "devkit_harness",
  dependencies = ["devkit"],
  test_targets = { host = {} },
}

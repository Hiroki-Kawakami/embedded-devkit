fun devkit => devkit.crate {
  name = "devkit_harness",
  dependencies = ["devkit", "devkit_image"],
  test_targets = { host = {} },
}

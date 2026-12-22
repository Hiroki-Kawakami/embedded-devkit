fun devkit => devkit.crate {
  name = "devkit_gfx",
  dependencies = ["devkit", "unicode"],
  test_targets = { host = {} },
}

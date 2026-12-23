fun devkit => devkit.crate {
  name = "devkit_gfx",
  dependencies = ["devkit", "soc", "unicode"],
  test_targets = { host = {} },
}

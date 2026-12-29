fun devkit => devkit.crate {
  name = "media_engine",
  dependencies = ["devkit", "devkit_gfx", "soc"],
  test_targets = { host = {} },
}

fun devkit => devkit.crate {
  name = "devkit_ui",
  dependencies = ["devkit", "devkit_gfx", "media_engine", "devkit_nvs"],
  test_targets = { host = {} },
}

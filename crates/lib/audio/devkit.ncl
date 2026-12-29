fun devkit => devkit.crate {
  name = "devkit_audio",
  dependencies = ["devkit", "soc"],
  test_targets = { host = {} },
}

fun devkit => devkit.crate {
  name = "devkit_audio",
  dependencies = ["devkit"],
  test_targets = { host = {} },
}

fun devkit => devkit.crate {
  name = "devkit_nvs",
  dependencies = ["devkit"],
  test_targets = { host = {} },
}

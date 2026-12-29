fun devkit => devkit.crate {
  name = "devkit_supplicant",
  dependencies = ["devkit_crypto"],
  test_targets = { host = {} },
}

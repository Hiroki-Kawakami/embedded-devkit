fun devkit => devkit.crate {
  name = "devkit_image",
  dependencies = ["devkit", "devkit_compression", "devkit_gfx"],
  test_targets = { host = {} },
}

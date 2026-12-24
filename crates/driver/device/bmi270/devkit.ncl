fun devkit => devkit.crate {
  name = "driver_bmi270",
  dependencies = ["devkit"],
  test_targets = { host = {} },
}

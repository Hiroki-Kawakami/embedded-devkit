fun devkit => devkit.crate {
  name = "driver_espressif",
  dependencies = ["devkit"],
  options = {
    gpio = devkit.choice ["v1", "v2"] {},
    ledc = devkit.choice ["v1", "v2"] {},
  },
  rustc.cfg = {
    espressif_gpio = devkit.options.self.gpio,
    espressif_ledc = devkit.options.self.ledc,
  },
}

fun devkit => devkit.crate {
  name = "driver_espressif",
  dependencies = ["devkit"],
  options.espressif = {
    gpio = devkit.choice ["v1", "v2"] {},
    ledc = devkit.choice ["v1", "v2"] {},
  },
  rustc.cfg = {
    espressif_gpio = devkit.options.espressif.gpio,
    espressif_ledc = devkit.options.espressif.ledc,
  },
}

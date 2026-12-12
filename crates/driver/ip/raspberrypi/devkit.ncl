fun devkit => devkit.crate {
  name = "driver_raspberrypi",
  dependencies = ["devkit"],
  options = {
    gpio = devkit.choice ["v1", "v2"] {},
    timer = devkit.choice ["v1", "v2"] {},
  },
  rustc.cfg = {
    raspberrypi_gpio = devkit.options.self.gpio,
    raspberrypi_timer = devkit.options.self.timer,
  },
}

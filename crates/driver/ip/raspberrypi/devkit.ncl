fun devkit => devkit.crate {
  name = "driver_raspberrypi",
  dependencies = ["devkit", "driver_raspberrypi_macros"],
  options = {
    gpio = devkit.choice ["v0", "v1"] {},
    pio = devkit.choice ["v0", "v1"] {},
    timer = devkit.choice ["v0", "v1"] {},
  },
  rustc.cfg = {
    raspberrypi_gpio = devkit.options.self.gpio,
    raspberrypi_pio = devkit.options.self.pio,
    raspberrypi_timer = devkit.options.self.timer,
  },
  test_targets = {
    host_v0 = { config.driver_raspberrypi = { gpio = "v0", pio = "v0", timer = "v0" } },
    host_v1 = { config.driver_raspberrypi = { gpio = "v1", pio = "v1", timer = "v1" } },
  },
}

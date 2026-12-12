fun devkit => devkit.app {
  name = "led_button",
  default_target = "pico",
  targets = {
    pico = { board = "raspberrypi_pico", runner = "swd" },
    xiao = { board = "xiao_esp32c6" },
  },
}

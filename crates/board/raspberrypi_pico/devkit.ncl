fun devkit => devkit.board {
  name = "board_raspberrypi_pico",
  extends = "generic_rp2040",
  dependencies = ["driver_cyw43", "driver_gpio_led", "soc_rp2040"],
  options = {
    board.wireless = devkit.bool { default = false },
  },
  rustc.cfg.raspberrypi_pico_wireless = devkit.config.board.wireless,
}

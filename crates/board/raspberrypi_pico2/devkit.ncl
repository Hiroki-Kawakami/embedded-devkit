fun devkit => devkit.board {
  name = "board_raspberrypi_pico2",
  extends = "generic_rp2350",
  dependencies = ["driver_cyw43", "driver_gpio_led", "soc_rp2350"],
  options = {
    board.wireless = devkit.bool { default = false },
  },
  rustc.cfg.raspberrypi_pico2_wireless = devkit.config.board.wireless,
}

fun devkit => devkit.board {
  name = "board_raspberrypi_pico2",
  extends = "generic_rp2350",
  dependencies = ["driver_gpio_led", "soc_rp2350"],
}

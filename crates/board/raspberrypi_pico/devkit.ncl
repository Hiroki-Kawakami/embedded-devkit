fun devkit => devkit.board {
  name = "board_raspberrypi_pico",
  extends = "generic_rp2040",
  dependencies = ["driver_gpio_led", "soc_rp2040"],
}

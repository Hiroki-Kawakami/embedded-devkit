fun devkit => devkit.board {
  name = "board_xiao_esp32c6",
  extends = "generic_esp32c6",
  dependencies = ["driver_gpio_button", "driver_gpio_led", "soc_esp32c6"],
  memory.flash.length = 0x400000,
  config.board_generic_esp32c6.console = "usb",
}

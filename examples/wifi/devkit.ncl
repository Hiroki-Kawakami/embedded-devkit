fun devkit => devkit.app {
  name = "wifi",
  default_target = "tab5",
  targets = {
    tab5 = { board = "m5stack_tab5" },
    pico_w = {
      board = "raspberrypi_pico",
      runner = "usb",
      config.board.wireless = true,
      config.board.console = "usb",
    },
    pico2_w = {
      board = "raspberrypi_pico2",
      runner = "usb",
      config.board.wireless = true,
      config.board.console = "usb",
    },
  },
}

fun devkit => devkit.app {
  name = "net",
  default_target = "xiao",
  dependencies = ["devkit_net"],
  targets = {
    xiao = { board = "xiao_esp32c6", config.soc.wireless = true },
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
    pico2_w_riscv = {
      board = "raspberrypi_pico2",
      runner = "usb",
      arch = "rv32imac",
      config.board.wireless = true,
      config.board.console = "usb",
    },
  },
}

fun devkit => devkit.app {
  name = "console",
  dependencies = ["devkit_harness"],
  default_target = "sim",
  targets = {
    pico = { board = "raspberrypi_pico", config.board.console = "usb" },
    pico2 = { board = "raspberrypi_pico2", config.board.console = "usb" },
    pico2_riscv = { board = "raspberrypi_pico2", arch = "rv32imac", config.board.console = "usb" },
    xiao = { board = "xiao_esp32c6" },
    tab5 = { board = "m5stack_tab5" },
    sim = { board = "generic_sim" },
  },
}

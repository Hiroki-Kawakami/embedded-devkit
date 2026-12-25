fun devkit => devkit.board {
  name = "board_generic_esp32p4",
  dependencies = ["soc_esp32p4"],
  soc = "esp32p4",
  memory.flash.length = 0x200000,
  options = {
    board.console = devkit.choice ["usb", "uart0"] { default = "uart0" },
  },
  host.console = if devkit.config.board.console == "uart0" then "uart" else devkit.config.board.console,
  rustc.cfg.generic_esp32p4_console = devkit.options.board.console,
}

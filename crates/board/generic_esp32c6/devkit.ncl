fun devkit => devkit.board {
  name = "board_generic_esp32c6",
  dependencies = ["devkit_ieee80211", "soc_esp32c6"],
  soc = "esp32c6",
  memory.flash.length = 0x200000,
  options = {
    board.console = devkit.choice ["usb", "uart0"] { default = "uart0" },
  },
  rustc.cfg.generic_esp32c6_console = devkit.options.board.console,
}

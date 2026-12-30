fun devkit => devkit.board {
  name = "board_generic_esp32p4",
  dependencies = ["soc_esp32p4", "usb_device"],
  soc = "esp32p4",
  memory.flash.length = 0x200000,
  options = {
    board.console = devkit.choice ["usb", "uart0"] { default = "uart0" },
    board.usb_pins = devkit.choice ["gpio24_25", "gpio26_27"] { default = "gpio26_27" },
  },
  host.console = if devkit.config.board.console == "uart0" then "uart" else devkit.config.board.console,
  rustc.cfg.generic_esp32p4_console = devkit.options.board.console,
  rustc.cfg.generic_esp32p4_usb_pins = devkit.options.board.usb_pins,
}

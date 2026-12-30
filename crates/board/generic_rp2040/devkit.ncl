fun devkit => devkit.board {
  name = "board_generic_rp2040",
  dependencies = ["devkit_usb", "soc_rp2040"],
  soc = "rp2040",
  memory.flash.length = 0x200000,
  config.soc = {
    flash_type = "w25q",
    xosc_hz = 12000000,
  },
  options = {
    board.console = devkit.choice ["uart0", "usb", "none"] { default = "uart0" },
  },
  host.console = if devkit.config.board.console == "uart0" then "uart" else devkit.config.board.console,
  rustc.cfg.generic_rp2040_console = devkit.options.board.console,
}

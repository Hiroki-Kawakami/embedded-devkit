fun devkit => devkit.board {
  name = "board_generic_rp2350",
  dependencies = ["devkit_usb", "soc_rp2350"],
  soc = "rp2350",
  memory.flash.length = 0x400000,
  config.soc.xosc_hz = 12000000,
  options = {
    board.console = devkit.choice ["uart0", "usb", "none"] { default = "uart0" },
  },
  host.console = if devkit.config.board.console == "uart0" then "uart" else devkit.config.board.console,
  rustc.cfg.generic_rp2350_console = devkit.options.board.console,
}

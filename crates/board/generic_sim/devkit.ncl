fun devkit => devkit.board {
  name = "board_generic_sim",
  dependencies = ["driver_sim_usb", "soc_sim"],
  soc = "sim",
  memory.flash.length = 0x400000,
  options = {
    board.usb_speed = devkit.choice ["full", "high"] { default = "high" },
    board.usb_detects_attach = devkit.bool { default = true },
    board.usb_host = devkit.bool { default = true },
  },
  rustc.cfg.generic_sim_usb_speed = devkit.options.board.usb_speed,
  rustc.cfg.generic_sim_usb_detects_attach = devkit.config.board.usb_detects_attach,
  rustc.cfg.generic_sim_usb_host = devkit.config.board.usb_host,
}

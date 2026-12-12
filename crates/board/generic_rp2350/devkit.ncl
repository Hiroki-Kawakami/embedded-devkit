fun devkit => devkit.board {
  name = "board_generic_rp2350",
  dependencies = ["soc_rp2350"],
  soc = "rp2350",
  memory.flash.length = 0x400000,
  config.soc.xosc_hz = 12000000,
}

fun devkit => devkit.board {
  name = "board_generic_sim",
  dependencies = ["soc_sim"],
  soc = "sim",
  memory.flash.length = 0x400000,
}

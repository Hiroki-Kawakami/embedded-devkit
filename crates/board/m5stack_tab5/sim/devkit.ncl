fun devkit => devkit.board {
  name = "board_m5stack_tab5_sim",
  extends = "generic_sim",
  dependencies = ["driver_sim_display", "driver_sim_imu", "driver_sim_touch"],
  memory.flash.length = 0x1000000,
  config.soc.psram_size = 0x2000000,
}

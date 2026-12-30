fun devkit => devkit.board {
  name = "board_m5stack_tab5_sim",
  extends = "generic_sim",
  dependencies = [
    "devkit_audio",
    "devkit_fs",
    "driver_i2s_audio",
    "driver_sim_audio",
    "driver_sim_directory_fs",
    "driver_sim_display",
    "driver_sim_imu",
    "driver_sim_sd_card",
    "driver_sim_touch",
  ],
  memory.flash.length = 0x1000000,
  config = {
    soc.psram_size = 0x2000000,
    board.usb_speed = "full",
    board.usb_detects_attach = false,
    board.usb_host = false,
  },
}

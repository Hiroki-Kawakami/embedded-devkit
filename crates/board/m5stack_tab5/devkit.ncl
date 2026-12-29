fun devkit => devkit.board {
  name = "board_m5stack_tab5",
  extends = "generic_esp32p4",
  dependencies = [
    "devkit_audio",
    "driver_bmi270",
    "driver_es8388",
    "driver_esp_hosted",
    "driver_gt911",
    "driver_i2s_audio",
    "driver_ili9881c",
    "driver_mipi_dsi_display",
    "driver_pi4ioe",
    "driver_pwm_brightness",
    "driver_sd_card",
    "driver_st712x",
    "soc_esp32p4",
  ],
  memory.flash.length = 0x1000000,
  config = {
    soc.psram_type = "ap-hex",
    board.console = "usb",
  },
}

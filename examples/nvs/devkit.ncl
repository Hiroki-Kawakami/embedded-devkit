fun devkit => devkit.app {
  name = "nvs",
  dependencies = ["devkit_nvs"],
  partitions = [
    { name = "nvs", type = "nvs", size = 0x6000 },
    { name = "app", type = "app" },
  ],
  default_target = "pico",
  targets = {
    pico = { board = "raspberrypi_pico", runner = "swd" },
    pico2 = { board = "raspberrypi_pico2", runner = "swd" },
    pico2_riscv = { board = "raspberrypi_pico2", runner = "swd", arch = "rv32imac" },
    xiao = { board = "xiao_esp32c6" },
    tab5 = { board = "m5stack_tab5" },
    sim = { board = "generic_sim" },
  },
}

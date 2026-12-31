fun devkit => devkit.app {
  name = "usb_msc",
  dependencies = ["devkit_usb"],
  options.usb_msc.disk = devkit.choice ["ram", "sd_card"] { default = "ram" },
  rustc.cfg.usb_msc_disk = devkit.options.usb_msc.disk,
  default_target = "sim",
  targets = {
    pico = { board = "raspberrypi_pico" },
    pico2 = { board = "raspberrypi_pico2" },
    pico2_riscv = { board = "raspberrypi_pico2", arch = "rv32imac" },
    tab5 = { board = "m5stack_tab5" },
    sim = { board = "generic_sim" },
    tab5_sim = { board = "m5stack_tab5_sim" },
  },
}

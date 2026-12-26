fun devkit => devkit.soc {
  name = "soc_sim",

  archs = ["rv32imac", "rv32imafc"],
  arch = "rv32imafc",
  max_cores = 2,
  cores = 2,
  memory = {
    sram = { origin = 0x80000000, length = 0xa0000 },
    flash = { origin = 0x40000000, xip = true },
  },
  boot_modes = {
    xip = { code = "flash", data = "sram" },
  },
  boot_mode = "xip",
  programs.app = {
    main_stack_size = 8192,
    interrupt_stack_size = 2048,
    code = { kernel = "ram" },
  },
  layout.flash.partition_table = { offset = 0x0 },
  partition_align = { app = 0x1000, data = 0x1000 },
  code_memory = { ram = "sram" },
  host.console = "socket",

  options.soc = {
    psram_address = devkit.int {},
    psram_size = devkit.int { range = [0, 0x10000000], default = 0 },
  },
  config.soc.psram_address = devkit.fixed 0x90000000,
}

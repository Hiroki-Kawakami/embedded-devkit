fun devkit => devkit.soc {
  name = "soc_esp32p4",
  dependencies = ["driver_espressif", "driver_synopsys", "soc_esp"],

  archs = ["rv32imafc"],
  arch = "rv32imafc",
  max_cores = 2,
  cores = 2,
  memory = {
    sram = { origin = 0x4ff40000, length = 0x60000 },
    sram_low = { origin = 0x4ff00000, length = 0x3fba4 },
    tcm = { origin = 0x30100000, length = 0x2000 },
    flash = { origin = 0x40000000, xip = true },
  },
  boot_modes = {
    xip = { code = "flash", data = "sram" },
    lrun = { code = "sram", data = "sram", load = ["bootloader", "app"] },
  },
  boot_mode = "xip",
  programs = {
    bootloader = { crate = "soc_esp_boot", profile = "release" },
    app = {
      main_stack_size = 8192,
      interrupt_stack_size = 2048,
      code = { kernel = "ram", uart_isr = "normal" },
    },
  },
  layout = {
    flash = {
      bootloader = { offset = 0x2000, length = 0xd000 },
      partition_table = { offset = 0xf000 },
    },
    ram.bootloader = { memory = "sram_low", offset = 0x0, length = 0x10000 },
  },
  partition_align = { app = 0x10000, "*" = 0x1000 },
  code_memory = { ram = "sram", tcm = "tcm" },
  host.usb_id = "303a:1001",

  options.soc = {
    revision = devkit.choice ["v1"] { default = "v1" },
    flash_type = devkit.choice ["generic"] { default = "generic" },
    cpu_clock_hz = devkit.choice [360000000] { default = 360000000 },
    psram_type = devkit.choice ["none", "ap-hex"] { default = "none" },
    psram_clock_hz = devkit.choice [20000000, 200000000] { default = 200000000 },
  },
  config = {
    riscv = {
      clic = devkit.fixed true,
      extra_registers = devkit.fixed true,
    },
    espressif = {
      gpio = devkit.fixed "v2",
      ledc = devkit.fixed "v2",
    },
  },
  rustc = {
    cfg = {
      esp32p4_revision = devkit.options.soc.revision,
      esp32p4_psram_type = devkit.options.soc.psram_type,
      esp32p4_sets_up_flash = std.record.has_field "load" devkit.target.boot_modes."%{devkit.target.boot_mode}",
    },
    link_search = ["."],
    link_args = ["-Trom_float.x"],
  },
}

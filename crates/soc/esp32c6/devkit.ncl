fun devkit => devkit.soc {
  name = "soc_esp32c6",
  dependencies = ["driver_espressif", "soc_esp"],
  rustc = {
    link_search = [".", "phy_blob"],
    link_args = ["-Trom_float.x", "-Tphy.x", "-Tesp32c6.rom.phy.ld", "-lphy"],
  },

  archs = ["rv32imac"],
  arch = "rv32imac",
  max_cores = 1,
  cores = 1,
  memory = {
    sram = { origin = 0x40800000, length = 0x7e610 },
    flash = { origin = 0x42000000, xip = true },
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
      bootloader = { offset = 0x0, length = 0xf000 },
      partition_table = { offset = 0xf000 },
    },
    ram.bootloader = { memory = "sram", offset = 0x66d08, length = 0x4000 },
  },
  partition_align = { app = 0x10000, "*" = 0x1000 },
  code_memory = { ram = "sram" },
  host.usb_id = "303a:1001",

  options.soc = {
    flash_type = devkit.choice ["generic"] { default = "generic" },
    cpu_clock_hz = devkit.choice [80000000, 160000000] { default = 160000000 },
    wireless = devkit.bool { default = false },
  },
  rustc.cfg = {
    esp32c6_wireless = devkit.config.soc.wireless,
    esp32c6_sets_up_flash = std.record.has_field "load" devkit.target.boot_modes."%{devkit.target.boot_mode}",
  },
  config.espressif = {
    gpio = devkit.fixed "v1",
    ledc = devkit.fixed "v1",
  },
}

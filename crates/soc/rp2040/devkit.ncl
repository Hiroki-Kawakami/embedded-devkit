fun devkit => devkit.soc {
  name = "soc_rp2040",
  dependencies = ["driver_arm", "driver_raspberrypi", "driver_synopsys", "soc_rp2"],

  archs = ["armv6m"],
  arch = "armv6m",
  max_cores = 2,
  cores = 2,
  memory = {
    sram = { origin = 0x20000000, length = 0x42000 },
    flash = { origin = 0x10000000, xip = true },
  },
  boot_modes = {
    xip = { code = "flash", data = "sram" },
    lrun = { code = "sram", data = "sram", load = ["bootloader", "app"] },
  },
  boot_mode = "xip",
  programs = {
    bootloader = { crate = "soc_rp2_boot", profile = "release" },
    app = {
      main_stack_size = 8192,
      interrupt_stack_size = 2048,
      code = { division = "ram", float = "ram", kernel = "ram", uart_isr = "normal" },
    },
  },
  layout = {
    flash = {
      bootloader = { offset = 0x0, length = 0x3000 },
      partition_table = { offset = 0x3000 },
    },
    ram.bootloader = { memory = "sram", offset = 0x3c000, length = 0x6000 },
  },
  partition_align = { "*" = 0x1000 },
  code_memory = { ram = "sram" },
  host = {
    usb_id = "2e8a:000a",
    debugger = { interface = "cmsis-dap", speed = 5000 },
  },

  options.soc = {
    flash_type = devkit.choice ["generic", "w25q"] { default = "generic" },
    sys_clock_hz = devkit.int { range = [48000000, 133000000], default = 125000000 },
    xosc_hz = devkit.int { range = [1000000, 15000000] },
  },
  config.raspberrypi = {
    gpio = devkit.fixed "v0",
    pio = devkit.fixed "v0",
    timer = devkit.fixed "v0",
  },
  rustc.cfg.rp2040_flash_type = devkit.options.soc.flash_type,
}

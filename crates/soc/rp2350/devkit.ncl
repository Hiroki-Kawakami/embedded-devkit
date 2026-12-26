fun devkit => devkit.soc {
  name = "soc_rp2350",
  dependencies = ["driver_arm", "driver_raspberrypi", "driver_synopsys", "soc_rp2"],

  archs = ["armv8m", "rv32imac"],
  arch = "armv8m",
  max_cores = 2,
  cores = 2,
  memory = {
    sram = { origin = 0x20000000, length = 0x82000 },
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
      code = { kernel = "ram", uart_isr = "normal" },
    },
  },
  layout = {
    flash = {
      bootloader = { offset = 0x0, length = 0x3000 },
      partition_table = { offset = 0x3000 },
    },
    ram.bootloader = { memory = "sram", offset = 0x7c000, length = 0x6000 },
  },
  partition_align = { "*" = 0x1000 },
  code_memory = { ram = "sram" },
  host = {
    usb_id = "2e8a:0009",
    debugger = { interface = "cmsis-dap", speed = 5000 },
  },

  options.soc = {
    package = devkit.choice ["qfn60", "qfn80"] { default = "qfn60" },
    sys_clock_hz = devkit.int { range = [48000000, 150000000], default = 150000000 },
    xosc_hz = devkit.int { range = [1000000, 15000000] },
  },
  config.raspberrypi = {
    gpio = devkit.fixed "v1",
    pio = devkit.fixed "v1",
    timer = devkit.fixed "v1",
  },
  rustc.cfg.rp2350_package = devkit.options.soc.package,
}

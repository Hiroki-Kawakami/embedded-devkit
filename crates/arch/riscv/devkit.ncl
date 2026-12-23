fun devkit => devkit.crate {
  name = "arch_riscv",
  dependencies = ["devkit"],
  options.riscv = {
    clic = devkit.bool { default = false },
    extra_registers = devkit.bool { default = false },
  },
  rustc = {
    cfg = {
      riscv_clic = devkit.config.riscv.clic,
      riscv_extra_registers = devkit.config.riscv.extra_registers,
    },
    link_search = ["."],
  },
}

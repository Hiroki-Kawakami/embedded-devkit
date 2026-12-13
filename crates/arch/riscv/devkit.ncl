fun devkit => devkit.crate {
  name = "arch_riscv",
  dependencies = ["devkit"],
  options = {
    riscv.clic = devkit.bool { default = false },
  },
  rustc = {
    cfg.riscv_clic = devkit.config.riscv.clic,
    link_search = ["."],
  },
}

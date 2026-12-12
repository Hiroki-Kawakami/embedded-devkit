fun devkit => devkit.crate {
  name = "arch_riscv",
  dependencies = ["devkit"],
  options = {
    clic = devkit.bool { default = false },
  },
  rustc = {
    cfg.riscv_clic = devkit.config.self.clic,
    link_search = ["."],
  },
}

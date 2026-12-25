fun devkit => devkit.crate {
  name = "arch_rv32imac",
  dependencies = ["arch_riscv"],
  triple = "riscv32imac-unknown-none-elf",
  toolchain = "nightly",
  rustc.link_args = ["--nmagic", "--build-id", "-Tlink.x"],
}

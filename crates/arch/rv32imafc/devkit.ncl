fun devkit => devkit.crate {
  name = "arch_rv32imafc",
  dependencies = ["arch_riscv"],
  triple = "riscv32imafc-unknown-none-elf",
  toolchain = "nightly",
  rustc.link_args = ["--nmagic", "--build-id", "-Tlink.x"],
}

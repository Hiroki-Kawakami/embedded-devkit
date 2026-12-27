fun devkit => devkit.crate {
  name = "arch_rv32imac",
  dependencies = ["arch_riscv"],
  triple = "riscv32imac-unknown-none-elf",
  toolchain = "nightly",
  # Or functions that do not return would not save what they return to, and the
  # calls that led to a panic could not be found.
  unwind_tables = true,
  rustc.link_args = ["--nmagic", "--build-id", "-Tlink.x"],
}

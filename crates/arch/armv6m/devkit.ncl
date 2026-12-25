fun devkit => devkit.crate {
  name = "arch_armv6m",
  dependencies = ["devkit"],
  triple = "thumbv6m-devkit-none-eabi",
  custom_target = true,
  toolchain = "nightly",
  rustc = {
    link_search = ["."],
    link_args = ["--nmagic", "--build-id", "-Tlink.x"],
  },
}

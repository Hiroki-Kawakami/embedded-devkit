fun devkit => devkit.crate {
  name = "arch_armv8m",
  dependencies = ["devkit"],
  triple = "thumbv8m.main-none-eabihf",
  toolchain = "nightly",
  rustc = {
    link_search = ["."],
    link_args = ["--nmagic", "--build-id", "-Tlink.x"],
  },
}

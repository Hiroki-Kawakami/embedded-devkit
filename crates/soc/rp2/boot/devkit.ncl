fun devkit => devkit.crate {
  name = "soc_rp2_boot",
  kind = "bin",
  dependencies = ["devkit", "devkit_boot", "soc", "board"],
  rustc = {
    opt_level = "z",
    codegen_units = 1,
    lto = true,
    link_search = ["."],
    link_args = if devkit.target.soc == "rp2040" then ["-Tboot2.x"] else [],
  },
}

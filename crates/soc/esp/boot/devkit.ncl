fun devkit => devkit.crate {
  name = "soc_esp_boot",
  kind = "bin",
  dependencies = ["devkit", "devkit_boot", "soc", "board"],
  rustc = {
    opt_level = "z",
    codegen_units = 1,
    lto = true,
  },
}

fun devkit => devkit.crate {
  name = "driver_sim_audio",
  dependencies = ["devkit", "driver_i2s_audio", "soc"],
}

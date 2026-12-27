fun devkit => devkit.app {
  name = "ui",
  dependencies = ["devkit_gfx", "devkit_harness", "devkit_ui", "media_engine"],
  resources = "resources/resources.ncl",
  partitions = [
    { name = "nvs", type = "nvs", size = 0x6000 },
    { name = "app", type = "app", size = 0x200000 },
    { name = "assets", type = "resources", size = 0x300000 },
  ],
  default_target = "tab5",
  targets = {
    tab5 = { board = "m5stack_tab5", programs.app.main_stack_size = 16384 },
    sim = { board = "m5stack_tab5_sim", programs.app.main_stack_size = 16384 },
  },
}

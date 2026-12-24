fun devkit => devkit.app {
  name = "gfx",
  dependencies = ["devkit_gfx"],
  resources = "resources/resources.ncl",
  partitions = [
    { name = "app", type = "app", size = 0x200000 },
    { name = "assets", type = "resources", size = 0x200000 },
  ],
  default_target = "tab5",
  targets = {
    tab5 = { board = "m5stack_tab5" },
    sim = { board = "m5stack_tab5_sim" },
  },
}

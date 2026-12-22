fun devkit => devkit.app {
  name = "media_engine_example",
  dependencies = ["devkit_gfx", "media_engine"],
  default_target = "tab5",
  targets = {
    tab5 = { board = "m5stack_tab5" },
  },
}

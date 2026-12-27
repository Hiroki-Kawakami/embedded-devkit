fun devkit => devkit.app {
  name = "touch",
  dependencies = ["devkit_harness"],
  default_target = "tab5",
  targets = {
    tab5 = { board = "m5stack_tab5" },
    sim = { board = "m5stack_tab5_sim" },
  },
}

fun devkit => devkit.app {
  name = "display",
  default_target = "tab5",
  targets = {
    tab5 = { board = "m5stack_tab5" },
  },
}

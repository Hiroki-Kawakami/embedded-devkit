fun devkit => devkit.app {
  name = "wifi",
  default_target = "tab5",
  targets = {
    tab5 = { board = "m5stack_tab5" },
  },
}

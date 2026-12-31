fun devkit => devkit.app {
  name = "usb_host",
  dependencies = ["devkit_fs", "devkit_usb"],
  programs.app.main_stack_size = 16384,
  default_target = "sim",
  targets = {
    sim = { board = "generic_sim" },
    tab5 = { board = "m5stack_tab5" },
  },
}

fun devkit => devkit.app {
  name = "usb_host",
  dependencies = ["devkit_usb"],
  default_target = "sim",
  targets = {
    sim = { board = "generic_sim" },
  },
}

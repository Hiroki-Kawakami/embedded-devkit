fun devkit => devkit.crate {
  name = "driver_esp_hosted",
  dependencies = ["devkit"],
  options.esp_hosted.thread = devkit.thread { stack_size = 8192, priority = 20 },
}

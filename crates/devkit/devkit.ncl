fun devkit => devkit.crate {
  name = "devkit",
  dependencies = ["devkit_macros"],
  options.devkit.sched_stats = devkit.bool { default = false },
  options.device.stack_size = devkit.int { range = [1024, 1048576], default = 4096 },
  options.console.format = devkit.choice ["packet", "text"] { default = "packet" },
  rustc.cfg.devkit_sched_stats = devkit.config.devkit.sched_stats,
  rustc.cfg.devkit_console_format = devkit.options.console.format,
  test_targets = {
    host = {},
    host_stats = { config.devkit.sched_stats = true },
  },
}

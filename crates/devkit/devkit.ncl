fun devkit => devkit.crate {
  name = "devkit",
  dependencies = ["devkit_macros"],
  options.devkit.sched_stats = devkit.bool { default = false },
  options.device.stack_size = devkit.int { range = [1024, 1048576], default = 4096 },
  rustc.cfg.devkit_sched_stats = devkit.config.devkit.sched_stats,
  test_targets = {
    host = {},
    host_stats = { config.devkit.sched_stats = true },
  },
}

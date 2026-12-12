fun devkit => devkit.crate {
  name = "devkit",
  dependencies = ["devkit_macros"],
  options = {
    sched_stats = devkit.bool { default = false },
  },
  rustc.cfg.devkit_sched_stats = devkit.config.self.sched_stats,
  test_targets = {
    host = {},
    host_stats = { config.devkit.sched_stats = true },
  },
}

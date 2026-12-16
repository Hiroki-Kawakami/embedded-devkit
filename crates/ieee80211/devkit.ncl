fun devkit => devkit.crate {
  name = "devkit_ieee80211",
  dependencies = ["devkit", "devkit_crypto", "devkit_supplicant"],
  test_targets = { host = {} },
  options.ieee80211.stack_size = devkit.int { range = [2048, 1048576], default = 8192 },
}

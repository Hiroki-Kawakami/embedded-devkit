fun devkit => devkit.crate {
  name = "devkit_ieee80211",
  dependencies = ["devkit", "devkit_crypto", "devkit_supplicant"],
  test_targets = { host = {} },
}

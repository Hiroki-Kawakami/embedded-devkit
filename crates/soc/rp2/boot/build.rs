/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::path::PathBuf;

fn main() {
    println!("cargo::rerun-if-changed=boot2.x");
    if std::env::var("CARGO_CFG_DEVKIT_SOC").as_deref() != Ok("rp2040") {
        return;
    }
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    std::fs::copy("boot2.x", out.join("boot2.x")).unwrap();
    println!("cargo::rustc-link-search={}", out.display());
    println!("cargo::rustc-link-arg-bins=-Tboot2.x");
}

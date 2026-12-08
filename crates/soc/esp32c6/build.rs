/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::path::PathBuf;

fn main() {
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let generated = std::env::var("DEVKIT_GENERATED").expect("DEVKIT_GENERATED is not set; run `devkit switch`");
    for name in ["memory.x", "code.x", "places.x", "copy.x", "config.rs"] {
        let file = PathBuf::from(&generated).join(name);
        if let Err(e) = std::fs::copy(&file, out.join(name)) {
            panic!("{}: {e}; run `devkit switch`", file.display());
        }
        println!("cargo::rerun-if-changed={}", file.display());
    }
    println!("cargo::rerun-if-env-changed=DEVKIT_GENERATED");
    println!("cargo::rustc-link-search={}", out.display());
}

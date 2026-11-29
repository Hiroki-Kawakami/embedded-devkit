/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

#![no_std]
#![no_main]

use devkit::info;

devkit::entry!(main);

fn main() -> ! {
    let mut count: u32 = 0;
    loop {
        info!("hello {count}");
        count = count.wrapping_add(1);
        for _ in 0..1_000_000 {
            core::hint::spin_loop();
        }
    }
}

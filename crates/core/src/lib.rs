/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

#![no_std]

/// Makes `$main` (a `fn() -> !`) the application's entry point.
#[macro_export]
macro_rules! entry {
    ($main:path) => {
        #[unsafe(export_name = "__devkit_start")]
        extern "C" fn __devkit_start() -> ! {
            let main: fn() -> ! = $main;
            main()
        }
    };
}

#[cfg(target_os = "none")]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

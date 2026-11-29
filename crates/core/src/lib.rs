/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

#![no_std]

/// Makes `$main` (a `fn() -> !`) the program's entry point, with nothing
/// initialized but its memory.
#[macro_export]
macro_rules! raw_entry {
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
fn panic(info: &core::panic::PanicInfo) -> ! {
    devkit_log::write(format_args!("{info}\n"));
    loop {
        core::hint::spin_loop();
    }
}

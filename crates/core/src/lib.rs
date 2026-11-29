/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

#![cfg_attr(not(test), no_std)]

pub mod claim;
pub mod reg;
pub mod sync;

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

#[cfg(all(target_os = "none", not(test)))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    devkit_log::write(format_args!("{info}\n"));
    loop {
        core::hint::spin_loop();
    }
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

#![cfg_attr(target_os = "none", no_std)]
#![feature(allocator_ext)]
#![cfg_attr(target_os = "none", feature(core_intrinsics))]
#![cfg_attr(target_os = "none", allow(internal_features))]

extern crate alloc;

// Only the kernel uses it, which hosts leave out.
#[cfg(not(target_os = "none"))]
use devkit_log as _;

mod bitflags;
pub mod cache;
pub mod claim;
pub mod device;
pub mod executor;
pub mod hal;
pub mod heap;
pub mod partition;
pub mod platform;
pub mod reg;
mod ring_buffer;
pub mod sync;
pub mod thread;
pub mod time;
mod zeroable;

pub use devkit_macros::code;
pub use ring_buffer::RingBuffer;
pub use zeroable::Zeroable;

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
    thread::kernel::stop();
    devkit_log::write(format_args!("{info}\n"));
    loop {
        core::hint::spin_loop();
    }
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

#![cfg_attr(target_os = "none", no_std)]
#![feature(allocator_ext)]
#![cfg_attr(any(target_feature = "f", target_feature = "vfp2sp", not(target_os = "none")), feature(core_float_math))]
#![cfg_attr(target_os = "none", feature(core_intrinsics, linkage))]
#![cfg_attr(target_os = "none", allow(internal_features))]

extern crate alloc;
// For what the macros make of this crate's own code.
extern crate self as devkit;

mod bitflags;
pub mod cache;
pub mod claim;
pub mod console;
pub mod device;
pub mod executor;
pub mod hal;
pub mod heap;
mod io_buffer;
pub mod log;
pub mod math;
pub mod partition;
pub mod platform;
pub mod random;
pub mod reg;
mod ring_buffer;
pub mod sync;
pub mod thread;
pub mod time;
mod zeroable;

pub use devkit_macros::code;
pub use io_buffer::{IoBuffer, IoSlice, IoSliceMut};
pub use ring_buffer::RingBuffer;
pub use zeroable::Zeroable;

/// Makes `$main` (a `fn() -> !`) the application's entry point. The console
/// the bootloader left is taken over, the soc initialized, the kernel and the
/// thread of the device drivers started and the board initialized before it.
/// It runs as the first thread, of priority 5. The crate that uses it needs
/// the soc and the board as `soc` and `board`, which apps have.
#[macro_export]
macro_rules! entry {
    ($main:path) => {
        fn __devkit_main() -> ! {
            $crate::platform::report_calls();
            ::soc::init_early();
            ::board::init_early();
            ::soc::init();
            $crate::platform::start();
            if let Err(error) = $crate::device::start() {
                panic!("the device thread did not start: {error:?}");
            }
            $crate::executor::block_on(::board::init());
            let main: fn() -> ! = $main;
            main()
        }
        $crate::raw_entry!(__devkit_main);
    };
}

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
    console::write_text(format_args!("{info}\n"));
    thread::kernel::end_report();
    loop {
        core::hint::spin_loop();
    }
}

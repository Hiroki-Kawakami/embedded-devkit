/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Facade: devkit-core, devkit-log and the arch, soc and board crates of the
 * target.
 */

#![no_std]

pub use devkit_core::*;
pub use devkit_log as log;
pub use devkit_log::{debug, error, info, trace, warn};

#[cfg(devkit_arch = "armv6m")]
pub use arch_armv6m as arch;

#[cfg(devkit_arch = "armv8m")]
pub use arch_armv8m as arch;

#[cfg(devkit_arch = "rv32imac")]
pub use arch_rv32imac as arch;

#[cfg(devkit_arch = "rv32imafc")]
pub use arch_rv32imafc as arch;

#[cfg(devkit_soc = "rp2040")]
pub use soc_rp2040 as soc;

#[cfg(devkit_soc = "rp2350")]
pub use soc_rp2350 as soc;

#[cfg(devkit_soc = "esp32c6")]
pub use soc_esp32c6 as soc;

#[cfg(devkit_soc = "esp32p4")]
pub use soc_esp32p4 as soc;

#[cfg(devkit_board = "generic_rp2040")]
pub use board_generic_rp2040 as board;

#[cfg(devkit_board = "generic_rp2350")]
pub use board_generic_rp2350 as board;

#[cfg(devkit_board = "generic_esp32c6")]
pub use board_generic_esp32c6 as board;

#[cfg(devkit_board = "generic_esp32p4")]
pub use board_generic_esp32p4 as board;

#[cfg(devkit_board = "raspberrypi_pico")]
pub use board_raspberrypi_pico as board;

#[cfg(devkit_board = "raspberrypi_pico2")]
pub use board_raspberrypi_pico2 as board;

#[cfg(devkit_board = "xiao_esp32c6")]
pub use board_xiao_esp32c6 as board;

#[cfg(devkit_board = "m5stack_tab5")]
pub use board_m5stack_tab5 as board;

/// Makes `$main` (a `fn() -> !`) the application's entry point. The console
/// the bootloader left is taken over, the soc initialized, the kernel and the
/// thread of the device drivers started and the board initialized before it.
/// It runs as the first thread, of priority 5.
#[macro_export]
macro_rules! entry {
    ($main:path) => {
        fn __devkit_main() -> ! {
            $crate::init();
            let main: fn() -> ! = $main;
            main()
        }
        $crate::raw_entry!(__devkit_main);
    };
}

#[doc(hidden)]
pub fn init() {
    soc::init_early();
    board::init_early();
    soc::init();
    platform::start();
    if let Err(error) = device::start(device::Config::default()) {
        panic!("the device thread did not start: {error:?}");
    }
    executor::block_on(board::init());
}

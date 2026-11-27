/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Facade: devkit-core and the arch, soc and board crates of the target.
 */

#![no_std]

pub use devkit_core::*;

#[cfg(devkit_arch = "armv6m")]
pub use arch_armv6m as arch;

#[cfg(devkit_soc = "rp2040")]
pub use soc_rp2040 as soc;

#[cfg(devkit_board = "pico")]
pub use board_pico as board;

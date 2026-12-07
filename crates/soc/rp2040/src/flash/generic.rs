/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Any flash: the slow 03h reads that the boot ROM sets up.
 */

/// Sets up fast reads in place, of which there are none. Must not run from
/// flash.
pub fn init_fast_reads() {}

core::arch::global_asm!(
    ".section .code.ram.devkit_rp2040_fast_reads, \"ax\"",
    ".global devkit_rp2040_fast_reads",
    ".thumb_func",
    "devkit_rp2040_fast_reads:",
    "bx lr",
);

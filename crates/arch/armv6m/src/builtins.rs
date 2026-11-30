/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Replaces functions of compiler_builtins that the kernel calls, as those
 * cannot have `code`.
 */

use devkit_core::code;

/// `u32::leading_zeros`, which must not be used here.
#[code(kernel)]
#[unsafe(no_mangle)]
extern "C" fn __clzsi2(mut x: u32) -> usize {
    let mut zeros = 32;
    for shift in [16, 8, 4, 2, 1] {
        if x >> shift != 0 {
            x >>= shift;
            zeros -= shift;
        }
    }
    zeros - x as usize
}

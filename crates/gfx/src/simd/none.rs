/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Without a vector unit: every pixel is left to the caller.
 */

pub(super) unsafe fn blend565(_out: *mut u16, _back: *const u16, _front: *const u16, _n: usize, _a5: u32) -> usize {
    0
}

pub(super) unsafe fn tint565(_out: *mut u16, _n: usize, _color: u16, _a5: u32) -> usize {
    0
}

pub(super) unsafe fn tint888(_out: *mut u8, _n: usize, _color: [u8; 3], _a: u32) -> usize {
    0
}

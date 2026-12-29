/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * PIE, the vector unit of the ESP32-P4.
 */

use super::super::tables::WINDOW_SPLIT;
use crate::align::A16;

unsafe extern "C" {
    fn devkit_mp3_prepare();
    fn devkit_mp3_dot16(out: *mut i32, xh: *const i16, xl: *const i16, c: *const i16, rows: usize);
    fn devkit_mp3_dot24(out: *mut i32, xh: *const i16, xl: *const i16, c: *const i16, rows: usize);
    fn devkit_mp3_window(acc: *mut i32, vh: *const i16, vl: *const i16, c: *const i16);
}

/// To be called on the thread of the other functions, before them.
pub(crate) fn prepare() {
    unsafe { devkit_mp3_prepare() };
}

pub(crate) fn dot16<const N: usize>(out: &mut [i32], xh: &A16<[i16; 16]>, xl: &A16<[i16; 16]>, c: &A16<[i16; N]>, rows: usize) {
    assert!(rows > 0 && out.len() >= rows && N >= rows * 32);
    unsafe { devkit_mp3_dot16(out.as_mut_ptr(), xh.as_ptr(), xl.as_ptr(), c.as_ptr(), rows) };
}

pub(crate) fn dot24(out: &mut [i32], xh: &A16<[i16; 24]>, xl: &A16<[i16; 24]>, c: &A16<[i16; 864]>, rows: usize) {
    assert!(rows > 0 && out.len() >= rows && c.len() >= rows * 48);
    unsafe { devkit_mp3_dot24(out.as_mut_ptr(), xh.as_ptr(), xl.as_ptr(), c.as_ptr(), rows) };
}

pub(crate) fn window(acc: &mut A16<[i32; 32]>, vh: &[i16], vl: &[i16]) {
    assert!(vh.len() >= 1024 && vl.len() >= 1024);
    unsafe { devkit_mp3_window(acc.as_mut_ptr(), vh.as_ptr(), vl.as_ptr(), WINDOW_SPLIT.as_ptr()) };
}

core::arch::global_asm!(soc::pie_instructions!(), include_str!("esp32p4.S"));

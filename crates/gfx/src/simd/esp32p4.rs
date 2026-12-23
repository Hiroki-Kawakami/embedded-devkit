/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * PIE, the vector unit of the ESP32-P4. Each function does whole groups of
 * pixels and returns how many those were.
 */

unsafe extern "C" {
    fn devkit_gfx_blend565(out: *mut u16, back: *const u16, front: *const u16, n8: usize, a5: u32);
    fn devkit_gfx_tint565(out: *mut u16, n8: usize, color: u32, a5: u32);
    fn devkit_gfx_tint888(out: *mut u8, n16: usize, pattern: *const [u8; 48], a: u32);
}

pub(super) unsafe fn blend565(out: *mut u16, back: *const u16, front: *const u16, n: usize, a5: u32) -> usize {
    let groups = n / 8;
    if groups > 0 {
        unsafe { devkit_gfx_blend565(out, back, front, groups, a5) };
    }
    groups * 8
}

pub(super) unsafe fn tint565(out: *mut u16, n: usize, color: u16, a5: u32) -> usize {
    let groups = n / 8;
    if groups > 0 {
        unsafe { devkit_gfx_tint565(out, groups, u32::from(color), a5) };
    }
    groups * 8
}

pub(super) unsafe fn tint888(out: *mut u8, n: usize, color: [u8; 3], a: u32) -> usize {
    // Both weights have to fit a byte.
    let groups = if a > 0 && a < 256 { n / 16 } else { 0 };
    if groups > 0 {
        let pattern: [u8; 48] = core::array::from_fn(|i| color[i % 3]);
        unsafe { devkit_gfx_tint888(out, groups, &pattern, a) };
    }
    groups * 16
}

core::arch::global_asm!(soc::pie_instructions!(), include_str!("esp32p4.S"));

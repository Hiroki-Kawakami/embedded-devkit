/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Pixel loops, on the vector unit of the chip where it has one. The rest of
 * the pixels and other chips take the loops here, which give the same ones.
 */

#[cfg_attr(devkit_soc = "esp32p4", path = "simd/esp32p4.rs")]
#[cfg_attr(not(devkit_soc = "esp32p4"), path = "simd/none.rs")]
mod unit;

pub(crate) const SPREAD: u32 = 0x07E0_F81F;
// Half of a 5 bit alpha step in each field; without it layers darken by a level
// each, as the shift floors negative differences.
pub(crate) const SPREAD_ROUND: u32 = 0x0200_8010;

#[inline(always)]
pub(crate) const fn spread(v: u16) -> u32 {
    (v as u32 | (v as u32) << 16) & SPREAD
}

/// `front` over `back` by `a5` of 32.
#[inline(always)]
pub fn mix565(back: u16, front: u16, a5: u32) -> u16 {
    let b = spread(back);
    let difference = spread(front).wrapping_sub(b).wrapping_mul(a5).wrapping_add(SPREAD_ROUND);
    let out = b.wrapping_add(difference >> 5) & SPREAD;
    (out | out >> 16) as u16
}

/// `front` over `back` into `out` by `a5` of 32, `n` RGB565 pixels. `out` may
/// be `back`.
///
/// # Safety
/// All three have to be valid for `n` pixels.
pub unsafe fn blend565(out: *mut u16, back: *const u16, front: *const u16, n: usize, a5: u32) {
    let done = unsafe { unit::blend565(out, back, front, n, a5) };
    for i in done..n {
        unsafe { out.add(i).write(mix565(back.add(i).read(), front.add(i).read(), a5)) };
    }
}

/// `color`, B, G, R, over `n` such pixels at `out` by `alpha`, as
/// `Bgr888::blend` does.
///
/// # Safety
/// `out` has to be valid for `n` pixels.
pub unsafe fn tint888(out: *mut u8, n: usize, color: [u8; 3], alpha: u8) {
    let a = u32::from(alpha) + (u32::from(alpha) >> 7);
    let done = unsafe { unit::tint888(out, n, color, a) };
    for i in done..n {
        for (ch, &s) in color.iter().enumerate() {
            let p = unsafe { out.add(i * 3 + ch) };
            let v = u32::from(unsafe { p.read() });
            unsafe { p.write(((v * (256 - a) + u32::from(s) * a) >> 8) as u8) };
        }
    }
}

/// `color` over `n` RGB565 pixels at `out` by `a5` of 32.
///
/// # Safety
/// `out` has to be valid for `n` pixels.
pub unsafe fn tint565(out: *mut u16, n: usize, color: u16, a5: u32) {
    let done = unsafe { unit::tint565(out, n, color, a5) };
    for i in done..n {
        unsafe { out.add(i).write(mix565(out.add(i).read(), color, a5)) };
    }
}

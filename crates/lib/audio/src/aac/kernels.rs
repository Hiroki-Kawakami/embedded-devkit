/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The loops over whole rows, on the vector unit of the chip where it has one.
 * Both versions return the same integers unless a sum overflows, which those of
 * the decoder do not.
 */

#[cfg_attr(devkit_soc = "esp32p4", path = "kernels/esp32p4.rs")]
#[cfg_attr(not(devkit_soc = "esp32p4"), path = "kernels/scalar.rs")]
mod unit;

use devkit::math::mulh;

use super::tables::*;
pub(super) use unit::*;

/// `a * c` for a Q15 `c`, floored per product, `|a|` below 2^30.
#[inline(always)]
pub(super) fn mul15(a: i32, c: i32) -> i32 {
    mulh(a.wrapping_mul(2), c.wrapping_mul(65536))
}

/// The windows take each 32-bit sample as `hi * 65536 + lo` with `lo` signed,
/// and sum `hi * c + ((lo * c) >> 16)`.
#[inline(always)]
pub(super) unsafe fn split(hi: *mut i16, lo: *mut i16, v: i32) {
    unsafe {
        *hi = (v.wrapping_add(0x8000) >> 16) as i16;
        *lo = v as i16;
    }
}

#[inline(always)]
fn add(a: i32, b: i32) -> i32 {
    a.wrapping_add(b)
}

#[inline(always)]
fn sub(a: i32, b: i32) -> i32 {
    a.wrapping_sub(b)
}

#[inline(always)]
unsafe fn quarter(p: *mut i32, r: i32, i: i32) {
    unsafe {
        *p = r >> 2;
        *p.add(1) = i >> 2;
    }
}

#[inline(always)]
unsafe fn rotate_quarter(p: *mut i32, r: i32, i: i32, w: *const i32) {
    unsafe {
        let (w0, w1) = (*w, *w.add(1));
        *p = sub(mulh(r, w0), mulh(i, w1)) >> 1;
        *p.add(1) = add(mulh(r, w1), mulh(i, w0)) >> 1;
    }
}

unsafe fn fft64(z: *mut i32) {
    let tw = AAC_FFT_TWIDDLE31.as_ptr();
    let mut len = 64;
    while len >= 4 {
        let q = len >> 2;
        let step = 2 * (64 / len);
        for block in 0..64 / len {
            let b = block * len;
            for j in 0..q {
                unsafe {
                    let x0 = z.add(2 * (b + j));
                    let x1 = x0.add(2 * q);
                    let x2 = x1.add(2 * q);
                    let x3 = x2.add(2 * q);
                    let (ar, ai) = (add(*x0, *x2), add(*x0.add(1), *x2.add(1)));
                    let (br, bi) = (sub(*x0, *x2), sub(*x0.add(1), *x2.add(1)));
                    let (cr, ci) = (add(*x1, *x3), add(*x1.add(1), *x3.add(1)));
                    let (dr, di) = (sub(*x1, *x3), sub(*x1.add(1), *x3.add(1)));
                    quarter(x0, add(ar, cr), add(ai, ci));
                    if j != 0 {
                        rotate_quarter(x1, add(br, di), sub(bi, dr), tw.add(j * step));
                        rotate_quarter(x2, sub(ar, cr), sub(ai, ci), tw.add(2 * j * step));
                        rotate_quarter(x3, sub(br, di), add(bi, dr), tw.add(3 * j * step));
                    } else {
                        quarter(x1, add(br, di), sub(bi, dr));
                        quarter(x2, sub(ar, cr), sub(ai, ci));
                        quarter(x3, sub(br, di), add(bi, dr));
                    }
                }
            }
        }
        len = q;
    }
}

/// DCT-IV(128) in place scaled by 1/256; `tmp` holds 128 words.
pub(super) unsafe fn dct4_128(x: *mut i32, tmp: *mut i32) {
    unsafe {
        for n in 0..64 {
            let (vr, vi) = (*x.add(2 * n), *x.add(127 - 2 * n));
            let (wr, wi) = (AAC_DCT4_PRE31_128[2 * n], AAC_DCT4_PRE31_128[2 * n + 1]);
            *tmp.add(2 * n) = sub(mulh(vr, wr), mulh(vi, wi));
            *tmp.add(2 * n + 1) = add(mulh(vr, wi), mulh(vi, wr));
        }
        fft64(tmp);
        *x = *tmp >> 1;
        *x.add(127) = (*tmp.add(1) >> 1).wrapping_neg();
        for k in 1..64 {
            let t = tmp.add(2 * usize::from(AAC_FFT_POS_64[k]));
            let (wr, wi) = (AAC_DCT4_POST31_128[2 * k], AAC_DCT4_POST31_128[2 * k + 1]);
            *x.add(2 * k) = sub(mulh(*t, wr), mulh(*t.add(1), wi));
            *x.add(127 - 2 * k) = add(mulh(*t, wi), mulh(*t.add(1), wr)).wrapping_neg();
        }
    }
}

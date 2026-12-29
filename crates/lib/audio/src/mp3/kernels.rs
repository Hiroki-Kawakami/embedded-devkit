/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use super::tables::{WINDOW_OFF, WINDOW_SPLIT};
use crate::align::A16;
use crate::sample::sat32;

/// `v` as `hi * 65536 + lo`, `lo` signed.
#[inline(always)]
pub(super) fn split(hi: &mut i16, lo: &mut i16, v: i32) {
    *hi = (v.wrapping_add(0x8000) >> 16) as i16;
    *lo = v as i16;
}

/// `out[r] = sat(sum xh * ch) + sat((sum xh * cl + xl * ch) >> 16)` over `N`
/// inputs, about `sum (x * c) >> 32`, for the `[hi x N][lo x N]` rows of `c`.
fn dot<const N: usize>(out: &mut [i32], xh: &[i16; N], xl: &[i16; N], c: &[i16], rows: usize) {
    for (o, row) in out[..rows].iter_mut().zip(c.chunks_exact(2 * N)) {
        let (ch, cl) = row.split_at(N);
        let (mut a, mut b) = (0i64, 0i64);
        for k in 0..N {
            let (h, l) = (i32::from(xh[k]), i32::from(xl[k]));
            a += i64::from(h * i32::from(ch[k]));
            b += i64::from(h * i32::from(cl[k]) + l * i32::from(ch[k]));
        }
        *o = sat32(a).wrapping_add(sat32(b >> 16));
    }
}

pub(super) fn dot16<const N: usize>(out: &mut [i32], xh: &A16<[i16; 16]>, xl: &A16<[i16; 16]>, c: &A16<[i16; N]>, rows: usize) {
    assert!(N >= rows * 32);
    dot(out, xh, xl, &c[..], rows);
}

pub(super) fn dot24(out: &mut [i32], xh: &A16<[i16; 24]>, xl: &A16<[i16; 24]>, c: &A16<[i16; 864]>, rows: usize) {
    assert!(c.len() >= rows * 48);
    dot(out, xh, xl, &c[..], rows);
}

/// `acc[j]` = sum over the window rows `p` of `vh[off_p + j] * c +
/// ((vl[off_p + j] * c) >> 16)`, with `c` = `WINDOW_SPLIT` for output `j`.
pub(super) fn window(acc: &mut A16<[i32; 32]>, vh: &[i16], vl: &[i16]) {
    for g in 0..4 {
        for l in 0..8 {
            let j = 8 * g + l;
            let mut sum = 0i32;
            for p in 0..22 {
                let c = i32::from(WINDOW_SPLIT[(22 * g + p) * 8 + l]);
                let off = usize::from(WINDOW_OFF[p]) + j;
                sum = sum.wrapping_add(i32::from(vh[off]) * c).wrapping_add((i32::from(vl[off]) * c) >> 16);
            }
            acc[j] = sum;
        }
    }
}

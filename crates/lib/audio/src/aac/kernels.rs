/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use super::tables::*;

/// `a * c / 2` for a Q31 `c`.
#[inline(always)]
pub(super) fn mulh(a: i32, c: i32) -> i32 {
    ((i64::from(a) * i64::from(c)) >> 32) as i32
}

/// `a * c / 2` for a Q15 `c`, floored per product, as it also is when `a` is
/// split into two 16-bit halves.
#[inline(always)]
pub(super) fn mulh16(a: i32, c: i32) -> i32 {
    ((i64::from(a) * i64::from(c)) >> 16) as i32
}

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
fn shl(a: i32, n: u32) -> i32 {
    a.wrapping_shl(n)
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

#[inline(always)]
fn split_mul(hi: i16, lo: i16, c: i16) -> i32 {
    add(i32::from(hi) * i32::from(c), (i32::from(lo) * i32::from(c)) >> 16)
}

/// `u[p]` = sum over `j < 5` of `x[p - 64 j] * c[64 j + p]`.
pub(super) unsafe fn qmf_analysis(u: *mut i32, hi: *const i16, lo: *const i16, c: *const i16) {
    unsafe {
        for p in 0..64 {
            *u.add(p) = 0;
        }
        for j in 0..5 {
            let (h, l, cj) = (hi.sub(64 * j), lo.sub(64 * j), c.add(64 * j));
            for p in 0..64 {
                *u.add(p) = add(*u.add(p), split_mul(*h.add(p), *l.add(p), *cj.add(p)));
            }
        }
    }
}

/// `acc[k]` = sum over `t < 10` of `v[(t / 2) * 256 + (t % 2) * 192 + k] * c[64 t + k]`.
pub(super) unsafe fn qmf_synthesis(acc: *mut i32, hi: *const i16, lo: *const i16, c: *const i16) {
    unsafe {
        for k in 0..64 {
            *acc.add(k) = 0;
        }
        for t in 0..10 {
            let off = (t >> 1) * 256 + (t & 1) * 192;
            let (h, l, ct) = (hi.add(off), lo.add(off), c.add(64 * t));
            for k in 0..64 {
                *acc.add(k) = add(*acc.add(k), split_mul(*h.add(k), *l.add(k), *ct.add(k)));
            }
        }
    }
}

#[inline(always)]
fn cmul15(ar: i32, ai: i32, w0: i16, w1: i16) -> (i32, i32) {
    let (w0, w1) = (i32::from(w0), i32::from(w1));
    (sub(mulh16(ar, w0), mulh16(ai, w1)), add(mulh16(ar, w1), mulh16(ai, w0)))
}

#[inline(always)]
fn bitrev5(k: usize) -> usize {
    (k & 1) << 4 | (k & 2) << 2 | (k & 4) | (k & 8) >> 2 | (k & 16) >> 4
}

/// DCT-IV(64) scaled by 1/128 of four interleaved transforms, `x[k * 4 + lane]`,
/// with Q15 twiddles; `tmp` holds 256 words.
pub(super) unsafe fn dct4_64x4(x: *mut i32, tmp: *mut i32) {
    unsafe {
        let re = tmp;
        let im = tmp.add(128);
        for l in 0..4 {
            for n in 0..32 {
                let (r, i) = cmul15(
                    *x.add(2 * n * 4 + l),
                    *x.add((63 - 2 * n) * 4 + l),
                    AAC_Q15_DCT64_PRE[2 * n],
                    AAC_Q15_DCT64_PRE[2 * n + 1],
                );
                *re.add(n * 4 + l) = r;
                *im.add(n * 4 + l) = i;
            }
            let mut len = 32;
            while len >= 2 {
                let h = len >> 1;
                let step = 32 / len;
                for b in (0..32).step_by(len) {
                    for j in 0..h {
                        let (a, c) = ((b + j) * 4 + l, (b + j + h) * 4 + l);
                        let (ar, ai, cr, ci) = (*re.add(a), *im.add(a), *re.add(c), *im.add(c));
                        *re.add(a) = add(ar, cr) >> 1;
                        *im.add(a) = add(ai, ci) >> 1;
                        let (dr, di) = (sub(ar, cr), sub(ai, ci));
                        if j == 0 {
                            *re.add(c) = dr >> 1;
                            *im.add(c) = di >> 1;
                        } else if len == 4 {
                            *re.add(c) = di >> 1;
                            *im.add(c) = dr.wrapping_neg() >> 1;
                        } else {
                            let w = 2 * j * step;
                            let (r, i) = cmul15(dr, di, AAC_Q15_FFT32[w], AAC_Q15_FFT32[w + 1]);
                            *re.add(c) = r;
                            *im.add(c) = i;
                        }
                    }
                }
                len >>= 1;
            }
            for k in 0..32 {
                let p = bitrev5(k) * 4 + l;
                let (ur, ui) = if k != 0 {
                    cmul15(*re.add(p), *im.add(p), AAC_Q15_DCT64_POST[2 * k], AAC_Q15_DCT64_POST[2 * k + 1])
                } else {
                    (*re.add(p) >> 1, *im.add(p) >> 1)
                };
                *x.add(2 * k * 4 + l) = ur;
                *x.add((63 - 2 * k) * 4 + l) = ui.wrapping_neg();
            }
        }
    }
}

#[inline(always)]
fn cmul_lane(ar: i32, ai: i32, t: &[i16], idx: usize) -> (i32, i32) {
    cmul15(ar, ai, t[8 * (idx >> 2) + (idx & 3)], t[8 * (idx >> 2) + 4 + (idx & 3)])
}

/// DCT-IV(1024) `X` of `x` scaled by 1/2048 with Q15 twiddles, left as
/// `x[k] = X[2k]` and `x[512 + k] = X[1023 - 2k]`; `tmp` holds 1024 words.
pub(super) unsafe fn dct4_1024(x: *mut i32, tmp: *mut i32) {
    unsafe {
        let re = tmp;
        let im = tmp.add(512);
        for n in 0..512 {
            let (r, i) = cmul_lane(*x.add(2 * n), *x.add(1023 - 2 * n), &AAC_Q15_DCT1024_PRE.0, n);
            *re.add(n) = r;
            *im.add(n) = i;
        }
        for l in 0..4 {
            let mut len = 128;
            while len >= 2 {
                let h = len >> 1;
                let step = 128 / len;
                for b in (0..128).step_by(len) {
                    for j in 0..h {
                        let (a, c) = ((b + j) * 4 + l, (b + j + h) * 4 + l);
                        let (ar, ai, cr, ci) = (*re.add(a), *im.add(a), *re.add(c), *im.add(c));
                        *re.add(a) = add(ar, cr) >> 1;
                        *im.add(a) = add(ai, ci) >> 1;
                        let (dr, di) = (sub(ar, cr), sub(ai, ci));
                        if j == 0 {
                            *re.add(c) = dr >> 1;
                            *im.add(c) = di >> 1;
                        } else if len == 4 {
                            *re.add(c) = di >> 1;
                            *im.add(c) = dr.wrapping_neg() >> 1;
                        } else {
                            let (r, i) = cmul_lane(dr, di, &AAC_Q15_FFT128.0, 4 * j * step);
                            *re.add(c) = r;
                            *im.add(c) = i;
                        }
                    }
                }
                len >>= 1;
            }
        }
        const SLOT_OF: [usize; 4] = [0, 64, 32, 96];
        for p in 0..32 {
            for i in 0..4 {
                let at = (p + SLOT_OF[i]) * 4;
                let mut gr = [*re.add(at) >> 1, 0, 0, 0];
                let mut gi = [*im.add(at) >> 1, 0, 0, 0];
                for l in 1..4 {
                    let idx = 12 * p + 4 * (l - 1) + i;
                    (gr[l], gi[l]) = cmul_lane(*re.add(at + l), *im.add(at + l), &AAC_Q15_DCT1024_MID.0, idx);
                }
                let (ar, ai) = (add(gr[0], gr[2]), add(gi[0], gi[2]));
                let (br, bi) = (sub(gr[0], gr[2]), sub(gi[0], gi[2]));
                let (cr, ci) = (add(gr[1], gr[3]), add(gi[1], gi[3]));
                let (dr, di) = (sub(gi[1], gi[3]), sub(gr[3], gr[1]));
                let zr = [add(ar, cr) >> 1, add(br, dr) >> 1, sub(ar, cr) >> 1, sub(br, dr) >> 1];
                let zi = [add(ai, ci) >> 1, add(bi, di) >> 1, sub(ai, ci) >> 1, sub(bi, di) >> 1];
                for q in 0..4 {
                    let k = (bitrev5(p) << 2) + i + 128 * q;
                    let (ur, ui) = if k != 0 {
                        cmul_lane(zr[q], zi[q], &AAC_Q15_DCT1024_POST.0, 4 * (p + 32 * q) + i)
                    } else {
                        (zr[q] >> 1, zi[q] >> 1)
                    };
                    *x.add(k) = ur;
                    *x.add(512 + k) = ui.wrapping_neg();
                }
            }
        }
    }
}

#[inline(always)]
fn cmul_vec(xr: i32, xi: i32, v0: i16, v4: i16) -> (i32, i32) {
    let (v0, v4) = (i32::from(v0), i32::from(v4));
    (sub(mulh16(xr, v0), mulh16(xi, v4)), add(mulh16(xr, v4), mulh16(xi, v0)))
}

#[inline(always)]
fn lane(k: usize, c: usize) -> usize {
    (k >> 2) * 8 + c * 4 + (k & 3)
}

/// A complex row of subbands is stored per group of four as `[re x4, im x4]`,
/// `k < 4 * groups`, and each product is `(x * c) >> 16`. Subbands 0-31 of the
/// delayed input `s` through the three-link all-pass `ap` (`[3 links][8 slots][64]`),
/// writing slot `w`, into `r`.
pub(super) unsafe fn ps_allpass(r: *mut i32, s: *const i32, ap: *mut i32, w: i32) {
    let table = &PS_ALLPASS.0;
    unsafe {
        for k in 0..32 {
            let l = k & 3;
            let (re, im) = (lane(k, 0), lane(k, 1));
            let t = &table[56 * (k >> 2)..];
            let (mut ir, mut ii) = cmul_vec(*s.add(re), *s.add(im), t[l], t[4 + l]);
            ir = shl(ir, 1);
            ii = shl(ii, 1);
            for m in 0..3 {
                let q = &t[8 + 16 * m..];
                let link = ap.add((m * 8 + ((w - 3 - m as i32) & 7) as usize) * 64);
                let (cr, ci) = cmul_vec(*link.add(re), *link.add(im), q[l], q[4 + l]);
                let (q8, q12) = (i32::from(q[8 + l]), i32::from(q[12 + l]));
                let tr = shl(sub(cr, mulh16(ir, q8)), 1);
                let ti = shl(sub(ci, mulh16(ii, q12)), 1);
                let dst = ap.add((m * 8 + w as usize) * 64);
                *dst.add(re) = add(ir, shl(mulh16(tr, q8), 1));
                *dst.add(im) = add(ii, shl(mulh16(ti, q12), 1));
                ir = tr;
                ii = ti;
            }
            *r.add(re) = ir;
            *r.add(im) = ii;
        }
    }
}

/// `r *= 2 * g`, `g` as `[g x4, g x4]` Q15.
pub(super) unsafe fn ps_gain(r: *mut i32, g: *const i16, groups: i32) {
    unsafe {
        for k in 0..4 * groups as usize {
            let v = g.add(8 * (k >> 2));
            let (re, im) = (lane(k, 0), lane(k, 1));
            *r.add(re) = shl(mulh16(*r.add(re), i32::from(*v.add(k & 3))), 1);
            *r.add(im) = shl(mulh16(*r.add(im), i32::from(*v.add(4 + (k & 3)))), 1);
        }
    }
}

/// `acc += step`, then with `c0`-`c3` the rounded upper halves of `acc`'s four
/// `[re x4, im x4]` Q30 pairs per group, `l, r = 4 * (l * c0 + r * c1),
/// 4 * (l * c2 + r * c3)`.
pub(super) unsafe fn ps_mix(l: *mut i32, r: *mut i32, acc: *mut i32, step: *const i32, groups: i32) {
    unsafe {
        for g in 0..groups as usize {
            let mut c = [[0i16; 8]; 4];
            for j in 0..4 {
                for n in 0..8 {
                    let at = 32 * g + 8 * j + n;
                    *acc.add(at) = add(*acc.add(at), *step.add(at));
                    c[j][n] = (add(*acc.add(at), 0x8000) >> 16) as i16;
                }
            }
            for n in 0..4 {
                let k = 4 * g + n;
                let (re, im) = (lane(k, 0), lane(k, 1));
                let (lr, li, rr, ri) = (*l.add(re), *l.add(im), *r.add(re), *r.add(im));
                let (ar, ai) = cmul_vec(lr, li, c[0][n], c[0][4 + n]);
                let (br, bi) = cmul_vec(rr, ri, c[1][n], c[1][4 + n]);
                let (cr, ci) = cmul_vec(lr, li, c[2][n], c[2][4 + n]);
                let (dr, di) = cmul_vec(rr, ri, c[3][n], c[3][4 + n]);
                *l.add(re) = shl(add(ar, br), 2);
                *l.add(im) = shl(add(ai, bi), 2);
                *r.add(re) = shl(add(cr, dr), 2);
                *r.add(im) = shl(add(ci, di), 2);
            }
        }
    }
}

/// [`ps_mix`] with only the re halves of the pairs, which it alone steps.
pub(super) unsafe fn ps_mix_real(l: *mut i32, r: *mut i32, acc: *mut i32, step: *const i32, groups: i32) {
    unsafe {
        for g in 0..groups as usize {
            let mut c = [[0i32; 4]; 4];
            for j in 0..4 {
                for n in 0..4 {
                    let at = 32 * g + 8 * j + n;
                    *acc.add(at) = add(*acc.add(at), *step.add(at));
                    c[j][n] = i32::from((add(*acc.add(at), 0x8000) >> 16) as i16);
                }
            }
            for n in 0..4 {
                for p in 0..2 {
                    let i = 8 * g + 4 * p + n;
                    let (x, y) = (*l.add(i), *r.add(i));
                    *l.add(i) = shl(add(mulh16(x, c[0][n]), mulh16(y, c[1][n])), 2);
                    *r.add(i) = shl(add(mulh16(x, c[2][n]), mulh16(y, c[3][n])), 2);
                }
            }
        }
    }
}

/// From interleaved re/im pairs to the group layout.
pub(super) unsafe fn ps_unzip(dst: *mut i32, src: *const i32, groups: i32) {
    unsafe {
        for g in 0..groups as usize {
            for n in 0..4 {
                *dst.add(8 * g + n) = *src.add(8 * g + 2 * n);
                *dst.add(8 * g + 4 + n) = *src.add(8 * g + 2 * n + 1);
            }
        }
    }
}

/// From the group layout to interleaved re/im pairs.
pub(super) unsafe fn ps_zip(dst: *mut i32, src: *const i32, groups: i32) {
    unsafe {
        for g in 0..groups as usize {
            for n in 0..4 {
                *dst.add(8 * g + 2 * n) = *src.add(8 * g + n);
                *dst.add(8 * g + 2 * n + 1) = *src.add(8 * g + 4 + n);
            }
        }
    }
}

/// `a[k * 4 + l] = 16 * re(x[l][k])`, `b[(63 - k) * 4 + l] = 16 * im(x[l][k])`.
pub(super) unsafe fn syn_in4(a: *mut i32, b: *mut i32, x: *const *const i32) {
    unsafe {
        for l in 0..4 {
            let row = *x.add(l);
            for k in 0..64 {
                *a.add(k * 4 + l) = (*row.add(2 * k)).wrapping_mul(16);
                *b.add((63 - k) * 4 + l) = (*row.add(2 * k + 1)).wrapping_mul(16);
            }
        }
    }
}

/// The synthesis `v` of four slots from their DCT-IV halves, split into hi/lo;
/// slot `l` lands at `hi - 128 * (l + 1)` and `lo - 128 * (l + 1)`.
pub(super) unsafe fn syn_v4(hi: *mut i16, lo: *mut i16, a: *const i32, b: *const i32) {
    unsafe {
        for l in 0..4 {
            let h = hi.sub(128 * (l + 1));
            let o = lo.sub(128 * (l + 1));
            for n in 0..64 {
                let an = *a.add(n * 4 + l);
                let bn = if n & 1 != 0 { (*b.add(n * 4 + l)).wrapping_neg() } else { *b.add(n * 4 + l) };
                split(h.add(n), o.add(n), sub(bn, an).wrapping_mul(2));
                split(h.add(127 - n), o.add(127 - n), add(an, bn).wrapping_mul(2));
            }
        }
    }
}

#[inline(always)]
fn pack_one(v: i32, shift: u32) -> i16 {
    (add(v, 1 << (shift - 1)) >> shift).clamp(-32768, 32767) as i16
}

/// `(v + (1 << (shift - 1))) >> shift` saturated to 16 bits, `n` samples,
/// interleaved with `b` when `b` is not null.
pub(super) unsafe fn pack(out: *mut i16, a: *const i32, b: *const i32, n: i32, shift: i32) {
    let (n, shift) = (n as usize, shift as u32);
    unsafe {
        if b.is_null() {
            for i in 0..n {
                *out.add(i) = pack_one(*a.add(i), shift);
            }
            return;
        }
        for i in 0..n {
            *out.add(2 * i) = pack_one(*a.add(i), shift);
            *out.add(2 * i + 1) = pack_one(*b.add(i), shift);
        }
    }
}

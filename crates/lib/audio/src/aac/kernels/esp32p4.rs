/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * PIE, the vector unit of the ESP32-P4. All operands but the output of `pack`
 * are on 16-byte boundaries.
 */

use alloc::boxed::Box;

use devkit::Zeroable;
use devkit::heap::{self, Caps};

use super::super::tables::*;
use crate::Result;
use crate::align::A16;

#[repr(C)]
struct Set {
    qmf_c: A16<[i16; 640]>,
    qmf_c2r: A16<[i16; 320]>,
    dct64_pre: A16<[i16; 256]>,
    dct64_fft: A16<[i16; 128]>,
    dct64_post: A16<[i16; 256]>,
    dct1024_pre: A16<[i16; 1024]>,
    dct1024_fft: A16<[i16; 512]>,
    dct1024_mid: A16<[i16; 768]>,
    dct1024_post: A16<[i16; 1024]>,
    long_windows: [[i16; 1024]; 2],
}

unsafe impl Zeroable for Set {}

static FLASH: Set = Set {
    qmf_c: SBR_QMF_C,
    qmf_c2r: SBR_QMF_C2R,
    dct64_pre: lanes(&AAC_Q15_DCT64_PRE),
    dct64_fft: lanes(&AAC_Q15_FFT32),
    dct64_post: lanes(&AAC_Q15_DCT64_POST),
    dct1024_pre: AAC_Q15_DCT1024_PRE,
    dct1024_fft: AAC_Q15_FFT128,
    dct1024_mid: AAC_Q15_DCT1024_MID,
    dct1024_post: AAC_Q15_DCT1024_POST,
    long_windows: [AAC_WIN_SINE_LONG, AAC_WIN_KBD_LONG],
};

/// Each `[wr, wi]` of `pairs` as `[wr x4, wi x4]`.
const fn lanes<const PAIRS: usize, const LANES: usize>(pairs: &[i16; PAIRS]) -> A16<[i16; LANES]> {
    assert!(LANES == 4 * PAIRS);
    let mut out = [0; LANES];
    let mut i = 0;
    while i < LANES {
        out[i] = pairs[i / 8 * 2 + i % 8 / 4];
        i += 1;
    }
    A16(out)
}

/// The tables of the transforms. Those of a decoder with SBR in external memory
/// are copied there: its data pushes them out of the cache every frame, and a line
/// missed in flash costs more. In internal memory that gains next to nothing.
pub(crate) struct Tables(Option<Box<Set, Caps>>);

impl Tables {
    pub(crate) fn new(sbr: bool, caps: Caps) -> Result<Self> {
        if !sbr || !caps.contains(Caps::EXTERNAL) {
            return Ok(Self(None));
        }
        let mut copy: Box<Set, Caps> = heap::zeroed_box(caps)?;
        unsafe { core::ptr::copy_nonoverlapping(&raw const FLASH, &raw mut *copy, 1) };
        Ok(Self(Some(copy)))
    }

    #[inline(always)]
    fn set(&self) -> &Set {
        self.0.as_deref().unwrap_or(&FLASH)
    }

    pub(crate) fn long_window(&self, kbd: bool) -> &[i16; 1024] {
        &self.set().long_windows[usize::from(kbd)]
    }
}

unsafe extern "C" {
    fn devkit_aac_prepare();
    fn devkit_aac_qmf_analysis(u: *mut i32, hi: *const i16, lo: *const i16, c: *const i16);
    fn devkit_aac_qmf_synthesis(acc: *mut i32, hi: *const i16, lo: *const i16, c: *const i16);
    fn devkit_aac_dct4_64x4(x: *mut i32, tmp: *mut i32, tables: *const [*const i16; 3]);
    fn devkit_aac_dct4_1024(x: *mut i32, tmp: *mut i32, tables: *const [*const i16; 4]);
    fn devkit_aac_ps_allpass(r: *mut i32, s: *const i32, ap: *mut i32, w: i32, table: *const i16);
    #[link_name = "devkit_aac_ps_gain"]
    pub(crate) fn ps_gain(r: *mut i32, g: *const i16, groups: i32);
    #[link_name = "devkit_aac_ps_mix"]
    pub(crate) fn ps_mix(l: *mut i32, r: *mut i32, acc: *mut i32, step: *const i32, groups: i32);
    #[link_name = "devkit_aac_ps_mix_real"]
    pub(crate) fn ps_mix_real(l: *mut i32, r: *mut i32, acc: *mut i32, step: *const i32, groups: i32);
    #[link_name = "devkit_aac_ps_unzip"]
    pub(crate) fn ps_unzip(dst: *mut i32, src: *const i32, groups: i32);
    #[link_name = "devkit_aac_ps_zip"]
    pub(crate) fn ps_zip(dst: *mut i32, src: *const i32, groups: i32);
    #[link_name = "devkit_aac_syn_in4"]
    pub(crate) fn syn_in4(a: *mut i32, b: *mut i32, x: *const *const i32);
    #[link_name = "devkit_aac_syn_v4"]
    pub(crate) fn syn_v4(hi: *mut i16, lo: *mut i16, a: *const i32, b: *const i32);
    #[link_name = "devkit_aac_pack"]
    pub(crate) fn pack(out: *mut i16, a: *const i32, b: *const i32, n: i32, shift: i32);
}

/// To be called on the thread of the other functions, before them.
pub(crate) fn prepare() {
    unsafe { devkit_aac_prepare() };
}

pub(crate) unsafe fn qmf_analysis(u: *mut i32, hi: *const i16, lo: *const i16, tables: &Tables) {
    unsafe { devkit_aac_qmf_analysis(u, hi, lo, tables.set().qmf_c2r.as_ptr()) };
}

pub(crate) unsafe fn qmf_synthesis(acc: *mut i32, hi: *const i16, lo: *const i16, tables: &Tables) {
    unsafe { devkit_aac_qmf_synthesis(acc, hi, lo, tables.set().qmf_c.as_ptr()) };
}

pub(crate) unsafe fn dct4_64x4(x: *mut i32, tmp: *mut i32, tables: &Tables) {
    let t = tables.set();
    unsafe { devkit_aac_dct4_64x4(x, tmp, &[t.dct64_pre.as_ptr(), t.dct64_fft.as_ptr(), t.dct64_post.as_ptr()]) };
}

pub(crate) unsafe fn dct4_1024(x: *mut i32, tmp: *mut i32, tables: &Tables) {
    let t = tables.set();
    let tables = [t.dct1024_pre.as_ptr(), t.dct1024_fft.as_ptr(), t.dct1024_mid.as_ptr(), t.dct1024_post.as_ptr()];
    unsafe { devkit_aac_dct4_1024(x, tmp, &tables) };
}

pub(crate) unsafe fn ps_allpass(r: *mut i32, s: *const i32, ap: *mut i32, w: i32) {
    unsafe { devkit_aac_ps_allpass(r, s, ap, w, PS_ALLPASS.as_ptr()) };
}

core::arch::global_asm!(soc::pie_instructions!(), include_str!("esp32p4.S"));

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The data caches, for memory that hardware reads or writes past them: the
 * L1 cache for L2MEM, and the L1 and L2 caches for the PSRAM.
 */

use core::ops::Range;

use devkit_core::sync::critical;

use crate::rom;

const L2MEM: Range<usize> = 0x4ff0_0000..0x4ffc_0000;
const PSRAM: Range<usize> = 0x4800_0000..0x4c00_0000;
/// The caches take one operation at a time, from either core, so each is
/// short enough not to hold off interrupts for long.
const CHUNK: usize = 4096;

fn caches(start: usize) -> &'static [u32] {
    if L2MEM.contains(&start) {
        &[rom::CACHE_MAP_L1_DCACHE]
    } else if PSRAM.contains(&start) {
        &[rom::CACHE_MAP_L1_DCACHE, rom::CACHE_MAP_L2_CACHE]
    } else {
        &[]
    }
}

fn in_chunks(start: usize, len: usize, f: impl Fn(u32, u32, u32)) {
    let caches = caches(start);
    let end = start + len;
    let mut at = start;
    while at < end {
        let size = (end - at).min(CHUNK);
        critical(|| {
            for &map in caches {
                f(map, at as u32, size as u32);
            }
        });
        at += size;
    }
}

pub(crate) fn writeback(start: usize, len: usize) {
    in_chunks(start, len, |map, at, size| unsafe {
        rom::Cache_WriteBack_Addr(map, at, size);
    });
}

/// # Safety
/// What was written to the lines of the range and not written back is lost.
pub(crate) unsafe fn invalidate(start: usize, len: usize) {
    in_chunks(start, len, |map, at, size| unsafe {
        rom::Cache_Invalidate_Addr(map, at, size);
    });
}

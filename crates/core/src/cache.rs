/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Memory that hardware reads or writes past the CPU's data caches.
 */

use crate::platform;

/// Writes what the CPU wrote of the memory out of its caches, for hardware to
/// read. Whole cache lines go, also bytes around the range that share them.
pub fn writeback(start: *const u8, len: usize) {
    platform::cache_writeback(start.addr(), len);
}

/// Drops what the caches hold of the memory, so that the CPU reads what
/// hardware wrote there.
///
/// # Safety
/// Whole cache lines are dropped: what the CPU wrote to them and not written
/// back is lost, also of bytes around the range that share them.
pub unsafe fn invalidate(start: *const u8, len: usize) {
    unsafe { platform::cache_invalidate(start.addr(), len) }
}

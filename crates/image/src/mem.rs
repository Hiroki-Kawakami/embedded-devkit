/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;

use devkit::Zeroable;
use devkit::heap::{self, Caps};

use crate::Result;

pub type Buffer<T = u8> = Box<[T], Caps>;

/// Where a buffer goes when the caller left `caps` open: outside the chip if
/// there is such memory.
pub fn default_caps() -> Caps {
    #[cfg(test)]
    crate::tests::heap();
    // Not `DEFAULT` alone, which would fill the memory inside the chip with
    // many small buffers of one picture.
    if heap::total_size(Caps::EXTERNAL) != 0 { Caps::EXTERNAL } else { Caps::DEFAULT }
}

/// Fast memory, for what is used all the time.
pub fn internal_caps() -> Caps {
    Caps::INTERNAL
}

pub(crate) fn buffer<T: Zeroable>(len: usize, caps: Option<Caps>) -> Result<Buffer<T>> {
    #[cfg(test)]
    crate::tests::heap();
    Ok(heap::zeroed_slice(len, caps.unwrap_or_else(default_caps))?)
}

pub(crate) fn internal_buffer<T: Zeroable>(len: usize) -> Result<Buffer<T>> {
    buffer(len, Some(internal_caps()))
}

/// Small working state.
pub(crate) fn small_buffer<T: Zeroable>(len: usize) -> Result<Buffer<T>> {
    buffer(len, Some(Caps::DEFAULT))
}

pub(crate) fn state<T: Zeroable>() -> Result<Box<T, Caps>> {
    #[cfg(test)]
    crate::tests::heap();
    Ok(heap::zeroed_box(Caps::DEFAULT)?)
}

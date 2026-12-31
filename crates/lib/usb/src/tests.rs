/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the tests of the modules share.
 */

pub mod cable;

use std::boxed::Box;
use std::sync::Once;
use std::vec;

use devkit::heap::{Caps, HeapRegion, add_region};

/// Before the first buffer.
pub fn use_heap() {
    static HEAP: Once = Once::new();
    HEAP.call_once(|| {
        let memory = Box::leak(vec![0u64; 256 * 1024].into_boxed_slice());
        let region = HeapRegion {
            start: memory.as_mut_ptr().cast(),
            len: memory.len() * 8,
            caps: Caps::DEFAULT.union(Caps::INTERNAL).union(Caps::DMA),
            cache_line: 1,
        };
        unsafe { add_region(region) }.unwrap();
    });
}

/// Before the first device of `devkit::device` that is registered.
pub fn start_devices() {
    static START: Once = Once::new();
    START.call_once(|| devkit::device::start().unwrap());
}

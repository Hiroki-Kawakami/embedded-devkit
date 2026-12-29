/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Copies on the 2D accelerator, a few in flight at a time.
 */

use alloc::boxed::Box;
use alloc::collections::VecDeque;
use core::ptr::NonNull;
use core::slice;

use devkit::executor::{block_on, timeout};
use devkit::time::Duration;
use devkit_gfx::{Image, ImageFormat, Size, Target};
use media_engine::{Job, Slot, Transform, transform};

use crate::error::{Error, Result};

const STALL_LOG: Duration = Duration::from_secs(1);

struct Lane {
    slot: Slot,
    target: Option<Target<'static>>,
}

/// Up to `N` copies, finished in the order they were started.
pub(crate) struct Copies<const N: usize> {
    // Before `lanes`, which the jobs use until they are dropped.
    jobs: VecDeque<Job<'static>>,
    lanes: Box<[Lane; N]>,
    next: usize,
}

unsafe impl<const N: usize> Send for Copies<N> {}

impl<const N: usize> Copies<N> {
    pub(crate) fn new() -> Self {
        let lanes = Box::new([const { Lane { slot: Slot::new(), target: None } }; N]);
        Self { jobs: VecDeque::with_capacity(N), lanes, next: 0 }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.jobs.is_empty()
    }

    pub(crate) fn is_full(&self) -> bool {
        self.jobs.len() == N
    }

    /// Fails while it is full.
    ///
    /// # Safety
    /// The pixels of both stay in use until the copy is finished.
    pub(crate) unsafe fn start(&mut self, op: &Transform<'static>, target: Target<'static>) -> Result<()> {
        if self.is_full() {
            return Err(Error::InvalidArgument);
        }
        // A lane is used again only once the job that had it is gone.
        let lane: *mut Lane = &raw mut self.lanes[self.next];
        let lane: &'static mut Lane = unsafe { &mut *lane };
        self.next = (self.next + 1) % N;
        self.jobs.push_back(transform(op, lane.target.insert(target), &mut lane.slot)?);
        Ok(())
    }

    /// Blocks until the oldest one is finished, which `stalled` is told about
    /// each second.
    pub(crate) fn finish_one(&mut self, mut stalled: impl FnMut()) -> Result<()> {
        let Some(mut job) = self.jobs.pop_front() else { return Ok(()) };
        block_on(async {
            loop {
                match timeout(STALL_LOG, &mut job).await {
                    Ok(result) => return Ok(result?),
                    Err(_) => stalled(),
                }
            }
        })
    }

    /// Blocks until all are finished, and returns the first error.
    pub(crate) fn finish(&mut self, mut stalled: impl FnMut()) -> Result<()> {
        let mut result = Ok(());
        while !self.is_empty() {
            result = result.and(self.finish_one(&mut stalled));
        }
        result
    }
}

/// `size` of `format`, packed at `ptr`.
///
/// # Safety
/// The pixels stay valid and unchanged for as long as the image is used.
pub(crate) unsafe fn packed_image(ptr: *const u8, format: ImageFormat, size: Size) -> Image<'static> {
    let len = format.row_bytes(usize::from(size.width)) * usize::from(size.height);
    let pixels = unsafe { slice::from_raw_parts(ptr, len) };
    Image::from_pixels(format, size.width, size.height, usize::from(size.width), pixels)
}

/// As `packed_image`, to draw in.
///
/// # Safety
/// Nothing else uses the pixels for as long as the target is used.
pub(crate) unsafe fn packed_target(ptr: *mut u8, format: ImageFormat, size: Size) -> Result<Target<'static>> {
    let len = format.row_bytes(usize::from(size.width)) * usize::from(size.height);
    let ptr = NonNull::new(ptr).ok_or(Error::InvalidArgument)?;
    unsafe { Target::from_raw(ptr, len, format, size, usize::from(size.width)) }.ok_or(Error::InvalidArgument)
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Memory that devices read and write by themselves.
 */

use alloc::sync::Arc;
use core::alloc::{AllocError, Allocator, Layout};
use core::marker::PhantomData;
use core::ops::{Bound, Deref, DerefMut, RangeBounds};
use core::ptr::NonNull;
use core::sync::atomic::{AtomicUsize, Ordering};

use crate::heap::Caps;

struct Memory {
    ptr: NonNull<u8>,
    layout: Layout,
    caps: Caps,
    /// The `IoSliceMut`s there are, each but the first cut from the one before.
    writers: AtomicUsize,
}

unsafe impl Send for Memory {}
unsafe impl Sync for Memory {}

impl Drop for Memory {
    fn drop(&mut self) {
        unsafe { self.caps.deallocate(self.ptr, self.layout) };
    }
}

/// Bytes that any device can take, in memory that suits all of them. A device
/// takes a slice of them, and the memory stays allocated until it is done, even
/// if the buffer is dropped.
///
/// To use the bytes panics if a transfer of them was leaked, as by
/// `mem::forget`, since the device may still use them.
pub struct IoBuffer {
    memory: Arc<Memory>,
    len: usize,
}

impl IoBuffer {
    /// What the start of a slice that a device takes is a multiple of.
    pub const ALIGN: usize = 4;

    /// Zeroed.
    pub fn new(len: usize) -> Result<Self, AllocError> {
        Self::new_in(len, Caps::empty())
    }

    /// From memory that also has `caps`, such as `Caps::INTERNAL`.
    pub fn new_in(len: usize, caps: Caps) -> Result<Self, AllocError> {
        let caps = caps | Caps::DMA | Caps::CACHE_ALIGNED;
        let size = len.max(1).checked_next_multiple_of(Self::ALIGN).ok_or(AllocError)?;
        let layout = Layout::from_size_align(size, Self::ALIGN).map_err(|_| AllocError)?;
        let ptr = caps.allocate_zeroed(layout)?.cast();
        Ok(Self { memory: Arc::new(Memory { ptr, layout, caps, writers: AtomicUsize::new(0) }), len })
    }

    /// For a device to read. Panics if `range` is past the end.
    pub fn slice(&self, range: impl RangeBounds<usize>) -> IoSlice<'_> {
        let (start, len) = resolve(range, self.len);
        IoSlice { memory: self.memory.clone(), start, len, _buffer: PhantomData }
    }

    /// For a device to write. Panics if `range` is past the end.
    pub fn slice_mut(&mut self, range: impl RangeBounds<usize>) -> IoSliceMut<'_> {
        self.check_unused();
        let (start, len) = resolve(range, self.len);
        IoSliceMut::new(self.memory.clone(), start, len)
    }

    fn check_unused(&self) {
        assert!(Arc::strong_count(&self.memory) == 1, "a leaked transfer may still use the buffer");
    }
}

impl Deref for IoBuffer {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        assert!(self.memory.writers.load(Ordering::Acquire) == 0, "a leaked transfer may still write the buffer");
        unsafe { core::slice::from_raw_parts(self.memory.ptr.as_ptr(), self.len) }
    }
}

impl DerefMut for IoBuffer {
    fn deref_mut(&mut self) -> &mut [u8] {
        self.check_unused();
        unsafe { core::slice::from_raw_parts_mut(self.memory.ptr.as_ptr(), self.len) }
    }
}

/// Bytes of an `IoBuffer` for a device to read.
pub struct IoSlice<'a> {
    memory: Arc<Memory>,
    start: usize,
    len: usize,
    _buffer: PhantomData<&'a [u8]>,
}

impl IoSlice<'_> {
    /// Panics if `range` is past the end.
    pub fn slice(&self, range: impl RangeBounds<usize>) -> IoSlice<'_> {
        let (start, len) = resolve(range, self.len);
        IoSlice { memory: self.memory.clone(), start: self.start + start, len, _buffer: PhantomData }
    }
}

impl Deref for IoSlice<'_> {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        unsafe { core::slice::from_raw_parts(self.memory.ptr.as_ptr().add(self.start), self.len) }
    }
}

impl<'a> From<&'a IoBuffer> for IoSlice<'a> {
    fn from(buffer: &'a IoBuffer) -> Self {
        buffer.slice(..)
    }
}

/// Bytes of an `IoBuffer` for a device to write.
pub struct IoSliceMut<'a> {
    memory: Arc<Memory>,
    start: usize,
    len: usize,
    /// The `writers` there are while none is cut from this one.
    depth: usize,
    _buffer: PhantomData<&'a mut [u8]>,
}

impl<'a> IoSliceMut<'a> {
    fn new(memory: Arc<Memory>, start: usize, len: usize) -> Self {
        let depth = memory.writers.fetch_add(1, Ordering::AcqRel) + 1;
        Self { memory, start, len, depth, _buffer: PhantomData }
    }

    /// Panics if `range` is past the end.
    pub fn slice_mut(&mut self, range: impl RangeBounds<usize>) -> IoSliceMut<'_> {
        self.check_unused();
        let (start, len) = resolve(range, self.len);
        IoSliceMut::new(self.memory.clone(), self.start + start, len)
    }

    fn check_unused(&self) {
        assert!(self.memory.writers.load(Ordering::Acquire) == self.depth, "a leaked transfer may still write the buffer");
    }
}

impl Drop for IoSliceMut<'_> {
    fn drop(&mut self) {
        self.memory.writers.fetch_sub(1, Ordering::AcqRel);
    }
}

impl Deref for IoSliceMut<'_> {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        self.check_unused();
        unsafe { core::slice::from_raw_parts(self.memory.ptr.as_ptr().add(self.start), self.len) }
    }
}

impl DerefMut for IoSliceMut<'_> {
    fn deref_mut(&mut self) -> &mut [u8] {
        self.check_unused();
        unsafe { core::slice::from_raw_parts_mut(self.memory.ptr.as_ptr().add(self.start), self.len) }
    }
}

impl<'a> From<&'a mut IoBuffer> for IoSliceMut<'a> {
    fn from(buffer: &'a mut IoBuffer) -> Self {
        buffer.slice_mut(..)
    }
}

fn resolve(range: impl RangeBounds<usize>, len: usize) -> (usize, usize) {
    let start = match range.start_bound() {
        Bound::Included(&start) => start,
        Bound::Excluded(&start) => start + 1,
        Bound::Unbounded => 0,
    };
    let end = match range.end_bound() {
        Bound::Included(&end) => end + 1,
        Bound::Excluded(&end) => end,
        Bound::Unbounded => len,
    };
    assert!(start <= end && end <= len, "{start}..{end} of a buffer of {len} bytes");
    (start, end - start)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heap::tests::use_global_heap;
    use std::mem::{ManuallyDrop, transmute};
    use std::panic::{AssertUnwindSafe, catch_unwind};

    /// Leaked as far as the buffer can tell, but freed when dropped after all.
    fn leak(buffer: &IoBuffer) -> IoSlice<'static> {
        unsafe { transmute(buffer.slice(..)) }
    }

    fn leak_mut(buffer: &mut IoBuffer) -> IoSliceMut<'static> {
        unsafe { transmute(buffer.slice_mut(..)) }
    }

    fn panics(f: impl FnOnce()) -> bool {
        catch_unwind(AssertUnwindSafe(f)).is_err()
    }

    #[test]
    fn slices_are_of_the_same_bytes() {
        let _heap = use_global_heap();
        let mut buffer = IoBuffer::new(10).unwrap();
        assert_eq!(buffer[..], [0; 10]);
        {
            let mut slice = buffer.slice_mut(4..);
            slice.slice_mut(..2).copy_from_slice(&[1, 2]);
            slice[5] = 3;
            assert_eq!(slice.len(), 6);
        }
        assert_eq!(buffer[..], [0, 0, 0, 0, 1, 2, 0, 0, 0, 3]);
        assert_eq!(buffer.slice(4..=8).slice(1..3)[..], [2, 0]);
        assert_eq!(IoSlice::from(&buffer).len(), 10);
        assert_eq!(IoBuffer::new(0).unwrap().len(), 0);
    }

    #[test]
    fn memory_lives_as_long_as_a_leaked_slice() {
        let _heap = use_global_heap();
        let mut buffer = IoBuffer::new(8).unwrap();
        let memory = Arc::downgrade(&buffer.memory);
        let leaked = leak_mut(&mut buffer);
        drop(buffer);
        assert!(memory.upgrade().is_some());
        drop(leaked);
        assert!(memory.upgrade().is_none());
    }

    #[test]
    fn bytes_that_a_device_may_use_are_not_touched() {
        let _heap = use_global_heap();
        let mut buffer = IoBuffer::new(8).unwrap();
        let leaked = leak_mut(&mut buffer);
        assert!(panics(|| assert_eq!(buffer[0], 0)));
        assert!(panics(|| drop(buffer.slice_mut(..))));
        drop(leaked);
        let leaked = leak(&buffer);
        assert_eq!(buffer[0], 0);
        assert!(panics(|| buffer[0] = 1));
        drop(leaked);
        buffer[0] = 1;
    }

    #[test]
    fn what_is_cut_from_a_slice_may_leak_too() {
        let _heap = use_global_heap();
        let mut buffer = IoBuffer::new(8).unwrap();
        let mut slice = buffer.slice_mut(..);
        let mut leaked = ManuallyDrop::new(slice.slice_mut(..4));
        let leaked: IoSliceMut<'static> = unsafe { transmute(ManuallyDrop::take(&mut leaked)) };
        assert!(panics(|| slice[0] = 1));
        drop(leaked);
        slice[0] = 1;
    }

    #[test]
    fn slices_end_with_the_buffer() {
        let _heap = use_global_heap();
        let buffer = IoBuffer::new(10).unwrap();
        assert!(panics(|| drop(buffer.slice(..11))));
    }
}

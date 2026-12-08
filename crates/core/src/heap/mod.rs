/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The heap: regions of memory, told apart by their `Caps`. Allocate only in
 * threads, with interrupts on. Memory may be freed anywhere.
 */

mod state;
#[cfg(test)]
pub(crate) mod tests;
mod tlsf;

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::alloc::{AllocError, Allocator, AllocatorClone, AllocatorNightly, Layout, StaticAllocator};
use core::ptr::{self, NonNull};
use core::sync::atomic::{AtomicUsize, Ordering};

use crate::sync::{Mutex, Spinlock};
use crate::zeroable::Zeroable;
use crate::{platform, thread};

use state::State;

crate::bitflags! {
    /// What memory is good for. Memory is allocated from the first region
    /// added that has all that is asked for, by `LARGE_SIZE` between internal
    /// and external memory if neither is asked for.
    pub struct Caps: u32 {
        /// Where memory comes from unless something else is asked for.
        const DEFAULT = 1 << 0;
        /// Inside the chip, and usable for any kind of access.
        const INTERNAL = 1 << 1;
        /// Outside the chip.
        const EXTERNAL = 1 << 2;
        const DMA = 1 << 3;
        /// Not of a region: shares no cache line with other allocations.
        const CACHE_ALIGNED = 1 << 4;
    }
}

impl Caps {
    /// One of the 16 that a soc may give a meaning of its own.
    pub const fn soc(n: u32) -> Self {
        assert!(n < 16);
        Self::from_bits_retain(1 << (16 + n))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct HeapRegion {
    pub start: *mut u8,
    pub len: usize,
    pub caps: Caps,
    /// 1 if it is not cached.
    pub cache_line: usize,
}

/// Adds a region, for good. Fails if it is too small, or if it is not
/// `INTERNAL` and what is takes no more of the heap's own data.
///
/// # Safety
/// The memory must be valid, and belong to the heap from now on.
/// `cache_line` must be a power of two.
pub unsafe fn add_region(region: HeapRegion) -> Result<(), AllocError> {
    unsafe { HEAP.add(region) }
}

/// How much of an allocation may be used, at least what was asked for.
///
/// # Safety
/// `p` must be allocated from the heap.
#[cfg(target_os = "none")]
pub(crate) unsafe fn usable_size(p: NonNull<u8>) -> usize {
    unsafe { HEAP.state.lock().usable_size(p) }
}

/// Allocations of at least this many bytes that name neither `INTERNAL` nor
/// `EXTERNAL` try `EXTERNAL` memory first, and smaller ones last.
pub const LARGE_SIZE: usize = 16 * 1024;

/// Changes `LARGE_SIZE` for the allocations from now on.
pub fn set_large_size(bytes: usize) {
    HEAP.large.store(bytes, Ordering::Relaxed);
}

static HEAP: Heap = Heap::new();

// How many blocks of the deferred list an operation frees.
const RECLAIMED: usize = 4;

struct Heap {
    state: Mutex<State>,
    /// Freed where the lock cannot be waited for. Each block starts with a
    /// pointer to the next.
    deferred: Spinlock<Deferred>,
    large: AtomicUsize,
}

struct Deferred(*mut u8);

unsafe impl Send for Deferred {}

fn may_lock() -> bool {
    platform::can_wait() && !thread::is_idle()
}

impl Heap {
    const fn new() -> Self {
        Self {
            state: Mutex::new(State::new()),
            deferred: Spinlock::new(Deferred(ptr::null_mut())),
            large: AtomicUsize::new(LARGE_SIZE),
        }
    }

    unsafe fn add(&self, region: HeapRegion) -> Result<(), AllocError> {
        unsafe { self.state.lock().add(region) }.ok_or(AllocError)
    }

    fn allocate(&self, caps: Caps, layout: Layout) -> Option<NonNull<u8>> {
        debug_assert!(may_lock(), "memory allocated in an interrupt handler or with interrupts off");
        let large = self.large.load(Ordering::Relaxed);
        let mut state = self.state.lock();
        self.reclaim(&mut state);
        if let Some(p) = state.allocate(caps, layout, large) {
            return Some(p);
        }
        let mut reclaimed = false;
        while self.reclaim(&mut state) {
            reclaimed = true;
        }
        if reclaimed { state.allocate(caps, layout, large) } else { None }
    }

    unsafe fn resize(&self, p: NonNull<u8>, caps: Caps, layout: Layout) -> bool {
        debug_assert!(may_lock(), "memory resized in an interrupt handler or with interrupts off");
        unsafe { self.state.lock().resize(p, caps, layout) }
    }

    unsafe fn free(&self, p: NonNull<u8>) {
        if may_lock() {
            let mut state = self.state.lock();
            unsafe { state.free(p) };
            self.reclaim(&mut state);
        } else {
            self.defer(p);
        }
    }

    fn defer(&self, p: NonNull<u8>) {
        self.deferred.with(|head| {
            unsafe { p.cast::<*mut u8>().write(head.0) };
            head.0 = p.as_ptr();
        });
    }

    /// Frees some of the deferred list; false if it was empty.
    fn reclaim(&self, state: &mut State) -> bool {
        let mut blocks = [None; RECLAIMED];
        self.deferred.with(|head| {
            for block in &mut blocks {
                *block = NonNull::new(head.0);
                let Some(p) = *block else { break };
                head.0 = unsafe { p.cast::<*mut u8>().read() };
            }
        });
        for p in blocks.into_iter().flatten() {
            unsafe { state.free(p) };
        }
        blocks[0].is_some()
    }
}

fn dangling(layout: Layout) -> NonNull<[u8]> {
    NonNull::slice_from_raw_parts(layout.dangling_ptr(), 0)
}

unsafe impl Allocator for Caps {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        if layout.size() == 0 {
            return Ok(dangling(layout));
        }
        let p = HEAP.allocate(*self, layout).ok_or(AllocError)?;
        Ok(NonNull::slice_from_raw_parts(p, layout.size()))
    }

    unsafe fn deallocate(&self, p: NonNull<u8>, layout: Layout) {
        if layout.size() != 0 {
            unsafe { HEAP.free(p) };
        }
    }

    unsafe fn grow(&self, p: NonNull<u8>, old: Layout, new: Layout) -> Result<NonNull<[u8]>, AllocError> {
        unsafe { reallocate(&HEAP, *self, p, old, new) }
    }

    unsafe fn grow_zeroed(&self, p: NonNull<u8>, old: Layout, new: Layout) -> Result<NonNull<[u8]>, AllocError> {
        unsafe {
            let grown = reallocate(&HEAP, *self, p, old, new)?;
            grown.cast::<u8>().add(old.size()).write_bytes(0, new.size() - old.size());
            Ok(grown)
        }
    }

    unsafe fn shrink(&self, p: NonNull<u8>, old: Layout, new: Layout) -> Result<NonNull<[u8]>, AllocError> {
        unsafe { reallocate(&HEAP, *self, p, old, new) }
    }
}

impl AllocatorNightly for Caps {}
unsafe impl AllocatorClone for Caps {}
unsafe impl StaticAllocator for Caps {}

unsafe fn reallocate(
    heap: &Heap,
    caps: Caps,
    p: NonNull<u8>,
    old: Layout,
    new: Layout,
) -> Result<NonNull<[u8]>, AllocError> {
    unsafe {
        if new.size() == 0 {
            if old.size() != 0 {
                heap.free(p);
            }
            return Ok(dangling(new));
        }
        if old.size() != 0 && heap.resize(p, caps, new) {
            return Ok(NonNull::slice_from_raw_parts(p, new.size()));
        }
        // Without the lock, as it may take long.
        let moved = heap.allocate(caps, new).ok_or(AllocError)?;
        if old.size() != 0 {
            moved.copy_from_nonoverlapping(p, old.size().min(new.size()));
            heap.free(p);
        }
        Ok(NonNull::slice_from_raw_parts(moved, new.size()))
    }
}

#[cfg(target_os = "none")]
mod global {
    use core::alloc::{GlobalAlloc, Layout};
    use core::ptr::{self, NonNull};

    use super::{Caps, HEAP, reallocate};

    struct Global;

    #[global_allocator]
    static GLOBAL: Global = Global;

    unsafe impl GlobalAlloc for Global {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            HEAP.allocate(Caps::DEFAULT, layout).map_or(ptr::null_mut(), NonNull::as_ptr)
        }

        unsafe fn dealloc(&self, p: *mut u8, _layout: Layout) {
            unsafe { HEAP.free(NonNull::new_unchecked(p)) };
        }

        unsafe fn realloc(&self, p: *mut u8, old: Layout, size: usize) -> *mut u8 {
            unsafe {
                let new = Layout::from_size_align_unchecked(size, old.align());
                reallocate(&HEAP, Caps::DEFAULT, NonNull::new_unchecked(p), old, new)
                    .map_or(ptr::null_mut(), |p| p.cast().as_ptr())
            }
        }
    }
}

/// `T` goes straight to the heap, so its size does not matter for the stack.
pub fn zeroed_box<T: Zeroable>(caps: Caps) -> Result<Box<T, Caps>, AllocError> {
    Ok(unsafe { Box::try_new_zeroed_in(caps)?.assume_init() })
}

pub fn zeroed_slice<T: Zeroable>(len: usize, caps: Caps) -> Result<Box<[T], Caps>, AllocError> {
    let block = Box::try_new_zeroed_slice_in(len, caps).map_err(|_| AllocError)?;
    Ok(unsafe { block.assume_init() })
}

/// An empty `Vec` with room for exactly `capacity` elements.
pub fn try_vec<T>(capacity: usize, caps: Caps) -> Result<Vec<T, Caps>, AllocError> {
    let mut v = Vec::new_in(caps);
    v.try_reserve_exact(capacity).map_err(|_| AllocError)?;
    Ok(v)
}

/// What was freed in an interrupt handler or with interrupts off counts only
/// after later allocations and frees.
pub fn free_size(caps: Caps) -> usize {
    HEAP.state.lock().free_size(caps)
}

/// The least there has been in each kind of region, added up.
pub fn minimum_free_size(caps: Caps) -> usize {
    HEAP.state.lock().minimum_free_size(caps)
}

/// An allocation of this size may still fail, as blocks are found by rough
/// sizes.
pub fn largest_free_block(caps: Caps) -> usize {
    HEAP.state.lock().largest_free_block(caps)
}

pub fn total_size(caps: Caps) -> usize {
    HEAP.state.lock().total_size(caps)
}

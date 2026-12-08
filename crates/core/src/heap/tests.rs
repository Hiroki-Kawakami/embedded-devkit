/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::alloc::{alloc, dealloc};
use std::thread;

use super::*;
use crate::platform::host::IN_INTERRUPT;
use crate::thread::IS_IDLE;

pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % n
    }

    /// From 1 to one of `limits`.
    pub fn size(&mut self, limits: &[usize]) -> usize {
        let limit = limits[self.below(limits.len())];
        1 + self.below(limit)
    }
}

/// Memory that starts `offset` bytes after a multiple of 4096.
pub struct Memory {
    base: *mut u8,
    offset: usize,
    len: usize,
}

unsafe impl Sync for Memory {}

impl Memory {
    pub fn new(len: usize, offset: usize) -> Self {
        Self { base: unsafe { alloc(Self::layout(len, offset)) }, offset, len }
    }

    fn layout(len: usize, offset: usize) -> Layout {
        Layout::from_size_align(len + offset, 4096).unwrap()
    }

    pub fn start(&self) -> *mut u8 {
        unsafe { self.base.add(self.offset) }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn contains(&self, p: *mut u8, size: usize) -> bool {
        p >= self.start() && p.addr() + size <= self.start().addr() + self.len
    }

    fn region(&self, caps: Caps, cache_line: usize) -> HeapRegion {
        HeapRegion { start: self.start(), len: self.len, caps, cache_line }
    }
}

impl Drop for Memory {
    fn drop(&mut self) {
        unsafe { dealloc(self.base, Self::layout(self.len, self.offset)) };
    }
}

/// Lets one test at a time use the global heap, which has to free everything.
pub fn use_global_heap() -> std::sync::MutexGuard<'static, bool> {
    static HAS_MEMORY: std::sync::Mutex<bool> = std::sync::Mutex::new(false);
    let mut guard = HAS_MEMORY.lock().unwrap();
    if !std::mem::replace(&mut *guard, true) {
        // Not freed, as it belongs to the heap for good.
        let memory = Box::leak(Box::new(Memory::new(200_000, 0)));
        unsafe { add_region(memory.region(SRAM, 1)).unwrap() };
    }
    guard
}

const SRAM: Caps =Caps::DEFAULT.union(Caps::INTERNAL).union(Caps::DMA);
const PSRAM: Caps = Caps::DEFAULT.union(Caps::EXTERNAL);
const OTHER: Caps = Caps::soc(3);

fn layout(size: usize, align: usize) -> Layout {
    Layout::from_size_align(size, align).unwrap()
}

fn free_size(heap: &Heap, caps: Caps) -> usize {
    heap.state.lock().free_size(caps)
}

fn deferred(heap: &Heap) -> usize {
    heap.deferred.with(|head| {
        let mut n = 0;
        let mut p = head.0;
        while !p.is_null() {
            n += 1;
            p = unsafe { p.cast::<*mut u8>().read() };
        }
        n
    })
}

fn free_in_interrupt(heap: &Heap, p: NonNull<u8>) {
    IN_INTERRUPT.set(true);
    unsafe { heap.free(p) };
    IN_INTERRUPT.set(false);
}

#[test]
fn random_operations_over_regions() {
    for seed in 1..=4 {
        let mut random = Random(seed);
        let regions = [
            (Memory::new(30_000, 1), SRAM, 1),
            (Memory::new(20_000, 5), SRAM, 1),
            (Memory::new(60_000, 0), PSRAM, 64),
            (Memory::new(4_000, 2), OTHER, 1),
            // Too large for what the first made.
            (Memory::new(100_000, 8), SRAM, 1),
            (Memory::new(30_000, 24), PSRAM, 64),
        ];
        let heap = Heap::new();
        let mut added = 0;
        let mut full = [0; 3];
        let mut live: Vec<(NonNull<u8>, Layout, Caps, u8)> = Vec::new();
        for step in 0..30_000u32 {
            if step % 2_000 == 0 && added < regions.len() {
                let (memory, caps, line) = &regions[added];
                // Internal memory may be full.
                added += unsafe { heap.add(memory.region(*caps, *line)) }.is_ok() as usize;
            }
            let check = |p: NonNull<u8>, layout: Layout, caps: Caps| {
                let of = regions[..added].iter().find(|r| r.0.contains(p.as_ptr(), layout.size())).unwrap();
                assert!(of.1.contains(caps - Caps::CACHE_ALIGNED));
                let line = if caps.contains(Caps::CACHE_ALIGNED) { of.2 } else { 1 };
                assert_eq!(p.addr().get() % layout.align().max(line), 0);
            };
            let verify = |&(p, layout, _, value): &(NonNull<u8>, Layout, Caps, u8)| {
                assert!((0..layout.size()).all(|i| unsafe { p.add(i).read() } == value));
            };
            match random.below(10) {
                0..=4 => {
                    let caps = [Caps::DEFAULT, Caps::INTERNAL, Caps::EXTERNAL, Caps::DMA, OTHER, SRAM, Caps::empty()];
                    let mut caps = caps[random.below(7)];
                    if random.below(3) == 0 {
                        caps |= Caps::CACHE_ALIGNED;
                    }
                    let layout = layout(random.size(&[32, 500, 5000]), 1 << random.below(8));
                    if let Some(p) = heap.allocate(caps, layout) {
                        check(p, layout, caps);
                        unsafe { p.write_bytes(step as u8, layout.size()) };
                        live.push((p, layout, caps, step as u8));
                    }
                }
                5 | 6 if !live.is_empty() => {
                    let n = random.below(live.len());
                    let (p, old, caps, value) = live[n];
                    let new = layout(1 + random.below(2 * old.size()), 1 << random.below(8));
                    if let Ok(moved) = unsafe { reallocate(&heap, caps, p, old, new) } {
                        let moved = moved.cast();
                        check(moved, new, caps);
                        verify(&(moved, layout(old.size().min(new.size()), 1), caps, value));
                        unsafe { moved.write_bytes(value, new.size()) };
                        live[n] = (moved, new, caps, value);
                    }
                }
                _ if !live.is_empty() => {
                    let block = live.swap_remove(random.below(live.len()));
                    verify(&block);
                    if random.below(4) == 0 {
                        free_in_interrupt(&heap, block.0);
                    } else {
                        unsafe { heap.free(block.0) };
                    }
                }
                _ => {}
            }
            if step % 101 == 0 {
                live.iter().for_each(verify);
            }
            if step == 29_000 {
                assert_eq!(added, regions.len());
                live.drain(..).for_each(|block| unsafe { heap.free(block.0) });
                while heap.reclaim(&mut heap.state.lock()) {}
                full = [SRAM, PSRAM, OTHER].map(|caps| free_size(&heap, caps));
                let total = [SRAM, PSRAM, OTHER].map(|caps| heap.state.lock().total_size(caps));
                // The data of the others is in internal memory.
                assert_eq!(full[1..], total[1..]);
                assert!((total[0] - 2_000..total[0]).contains(&full[0]));
            }
        }
        live.into_iter().for_each(|block| unsafe { heap.free(block.0) });
        while heap.reclaim(&mut heap.state.lock()) {}
        assert_eq!([SRAM, PSRAM, OTHER].map(|caps| free_size(&heap, caps)), full);
    }
}

#[test]
fn regions_share_a_space_if_alike() {
    let [a, b, c, d] = [(8_000, 0), (6_000, 0), (6_000, 0), (90_000, 0)].map(|(len, at)| Memory::new(len, at));
    let heap = Heap::new();
    let spaces = || heap.state.lock().spaces_count();
    unsafe {
        heap.add(a.region(SRAM, 1)).unwrap();
        heap.add(b.region(SRAM, 1)).unwrap();
        assert_eq!(spaces(), 1);
        heap.add(c.region(PSRAM, 1)).unwrap();
        assert_eq!(spaces(), 2);
        heap.add(d.region(SRAM, 1)).unwrap();
        assert_eq!(spaces(), 3);
        // Takes the first that can, whatever its divisions.
        let (small, medium) = (Memory::new(5_000, 0), Memory::new(70_000, 0));
        heap.add(small.region(SRAM, 1)).unwrap();
        heap.add(medium.region(SRAM, 1)).unwrap();
        assert_eq!(spaces(), 3);
    }
}

#[test]
fn regions_that_cannot_be_added() {
    let (internal, external, tiny) = (Memory::new(2_000, 0), Memory::new(4_000, 0), Memory::new(24, 0));
    let heap = Heap::new();
    unsafe {
        assert!(heap.add(external.region(PSRAM, 64)).is_err());
        assert!(heap.add(tiny.region(SRAM, 1)).is_err());
        heap.add(internal.region(SRAM, 1)).unwrap();
        let before = free_size(&heap, SRAM);
        assert!(heap.add(tiny.region(PSRAM, 64)).is_err());
        assert_eq!(free_size(&heap, SRAM), before);
        heap.add(external.region(PSRAM, 64)).unwrap();
        assert!(free_size(&heap, SRAM) < before);
    }
}

#[test]
fn takes_the_first_region_that_fits() {
    let (first, second) = (Memory::new(4_000, 0), Memory::new(20_000, 0));
    let heap = Heap::new();
    unsafe {
        heap.add(first.region(SRAM, 1)).unwrap();
        heap.add(second.region(PSRAM, 64)).unwrap();
    }
    let allocate = |caps, size| heap.allocate(caps, layout(size, 4));
    assert!(first.contains(allocate(Caps::DEFAULT, 100).unwrap().as_ptr(), 100));
    assert!(second.contains(allocate(Caps::DEFAULT, 8_000).unwrap().as_ptr(), 8_000));
    assert!(second.contains(allocate(Caps::EXTERNAL, 100).unwrap().as_ptr(), 100));
    assert!(allocate(Caps::INTERNAL, 8_000).is_none());
    assert!(allocate(Caps::INTERNAL | Caps::EXTERNAL, 8).is_none());
    assert!(allocate(OTHER, 8).is_none());
}

#[test]
fn large_allocations_prefer_external_memory() {
    let (sram, psram, other) = (Memory::new(40_000, 0), Memory::new(80_000, 0), Memory::new(40_000, 0));
    let heap = Heap::new();
    unsafe {
        heap.add(sram.region(SRAM, 1)).unwrap();
        heap.add(psram.region(PSRAM, 64)).unwrap();
        heap.add(other.region(SRAM.union(OTHER), 1)).unwrap();
    }
    let allocate = |caps, size| heap.allocate(caps, layout(size, 4)).unwrap().as_ptr();
    assert!(sram.contains(allocate(Caps::DEFAULT, LARGE_SIZE - 1), LARGE_SIZE - 1));
    assert!(psram.contains(allocate(Caps::DEFAULT, LARGE_SIZE), LARGE_SIZE));
    // What is asked for comes first.
    assert!(sram.contains(allocate(Caps::DMA, LARGE_SIZE), LARGE_SIZE));
    assert!(other.contains(allocate(OTHER, LARGE_SIZE), LARGE_SIZE));
    assert!(sram.contains(allocate(Caps::INTERNAL, 1_000), 1_000));
    // Then the other kind, if there is no room left.
    assert!(psram.contains(allocate(Caps::DEFAULT, 30_000), 30_000));
    assert!(psram.contains(allocate(Caps::DEFAULT, 30_000), 30_000));
    assert!(other.contains(allocate(Caps::DEFAULT, 20_000), 20_000));

    heap.large.store(64, Ordering::Relaxed);
    assert!(psram.contains(allocate(Caps::DEFAULT, 64), 64));
}

#[test]
fn cache_aligned_blocks_share_no_line() {
    let memory = Memory::new(20_000, 4);
    let heap = Heap::new();
    unsafe { heap.add(memory.region(SRAM, 32)).unwrap() };
    let mut lines = std::collections::HashSet::new();
    for size in [1, 31, 32, 33, 100] {
        let p = heap.allocate(Caps::CACHE_ALIGNED, layout(size, 1)).unwrap().addr().get();
        assert_eq!(p % 32, 0);
        for line in p / 32..(p + size).div_ceil(32) {
            assert!(lines.insert(line));
        }
        // Would be in the last line, if that were not the block's alone.
        let next = heap.allocate(Caps::DEFAULT, layout(1, 1)).unwrap().addr().get();
        assert!(!lines.contains(&(next / 32)));
    }
}

#[test]
fn frees_are_deferred_where_the_lock_cannot_be_waited_for() {
    let memory = Memory::new(8_000, 0);
    let heap = Heap::new();
    unsafe { heap.add(memory.region(SRAM, 1)).unwrap() };
    let full = free_size(&heap, SRAM);
    let mut blocks: Vec<_> = (0..12).map(|_| heap.allocate(SRAM, layout(16, 4)).unwrap()).collect();
    let left = free_size(&heap, SRAM);

    free_in_interrupt(&heap, blocks.pop().unwrap());
    crate::sync::critical(|| unsafe { heap.free(blocks.pop().unwrap()) });
    IS_IDLE.set(true);
    unsafe { heap.free(blocks.pop().unwrap()) };
    IS_IDLE.set(false);
    assert_eq!((deferred(&heap), free_size(&heap, SRAM)), (3, left));

    blocks.drain(..).for_each(|p| free_in_interrupt(&heap, p));
    assert_eq!(deferred(&heap), 12);
    let p = heap.allocate(SRAM, layout(16, 4)).unwrap();
    assert_eq!(deferred(&heap), 8);
    unsafe { heap.free(p) };
    assert_eq!(deferred(&heap), 4);

    // Fits only once all of them are free.
    let p = heap.allocate(SRAM, layout(full * 3 / 4, 4));
    assert_eq!(deferred(&heap), 0);
    unsafe { heap.free(p.unwrap()) };
    assert_eq!(free_size(&heap, SRAM), full);
}

#[test]
fn a_failing_allocation_reclaims_everything() {
    let memory = Memory::new(8_000, 0);
    let heap = Heap::new();
    unsafe { heap.add(memory.region(SRAM, 1)).unwrap() };
    let blocks: Vec<_> = core::iter::from_fn(|| heap.allocate(SRAM, layout(100, 4))).collect();
    assert!(blocks.len() > 50);
    blocks.into_iter().for_each(|p| free_in_interrupt(&heap, p));
    assert!(heap.allocate(SRAM, layout(5_000, 4)).is_some());
    assert_eq!(deferred(&heap), 0);
}

#[test]
#[cfg(debug_assertions)]
fn allocating_in_an_interrupt_panics() {
    let heap = Heap::new();
    IN_INTERRUPT.set(true);
    let allocate = std::panic::AssertUnwindSafe(|| heap.allocate(SRAM, layout(1, 1)));
    let result = std::panic::catch_unwind(allocate);
    IN_INTERRUPT.set(false);
    assert!(result.is_err());
}

#[test]
fn threads_share_the_heap() {
    let memory = Memory::new(100_000, 0);
    let heap = Heap::new();
    unsafe { heap.add(memory.region(SRAM, 1)).unwrap() };
    let full = free_size(&heap, SRAM);
    thread::scope(|s| {
        for seed in 1..=4 {
            let heap = &heap;
            s.spawn(move || {
                let mut random = Random(seed);
                let mut live = Vec::new();
                for step in 0..5_000u32 {
                    if random.below(2) == 0 {
                        let size = 8 + random.below(600);
                        if let Some(p) = heap.allocate(SRAM, layout(size, 4)) {
                            unsafe { p.write_bytes(seed as u8, size) };
                            live.push((p, size));
                        }
                    } else if !live.is_empty() {
                        let (p, size) = live.swap_remove(random.below(live.len()));
                        assert!((0..size).all(|i| unsafe { p.add(i).read() } == seed as u8));
                        if step % 3 == 0 {
                            free_in_interrupt(heap, p);
                        } else {
                            unsafe { heap.free(p) };
                        }
                    }
                }
                live.into_iter().for_each(|(p, _)| free_in_interrupt(heap, p));
            });
        }
    });
    while heap.reclaim(&mut heap.state.lock()) {}
    assert_eq!(free_size(&heap, SRAM), full);
}

#[test]
fn caps_allocate_collections() {
    let _heap = use_global_heap();
    let full = super::free_size(Caps::DEFAULT);
    assert_eq!(full, total_size(Caps::DEFAULT));

    let mut v: Vec<u32, Caps> = Vec::new_in(Caps::DMA);
    v.extend(0..1000);
    v.drain(10..);
    v.shrink_to_fit();
    assert_eq!(v, (0..10).collect::<Vec<_>>());
    let zeroed = zeroed_slice::<u64>(100, Caps::INTERNAL).unwrap();
    assert!(zeroed.iter().all(|&n| n == 0));
    assert!(zeroed_box::<[u32; 10_000]>(Caps::DEFAULT).unwrap().iter().all(|&n| n == 0));
    let mut exact = try_vec::<u16>(100, Caps::DEFAULT).unwrap();
    assert_eq!((exact.len(), exact.capacity()), (0, 100));
    exact.push(1);
    assert!(try_vec::<u64>(usize::MAX / 16, Caps::DEFAULT).is_err());
    assert!(zeroed_slice::<u8>(1 << 30, Caps::DEFAULT).is_err());
    assert!(zeroed_slice::<u8>(0, OTHER).is_ok_and(|s| s.is_empty()));
    assert!(largest_free_block(Caps::DEFAULT) < full);

    unsafe {
        let old = layout(10, 1);
        let p = Caps::DEFAULT.allocate_zeroed(old).unwrap().cast::<u8>();
        p.write_bytes(7, 10);
        let grown = Caps::DEFAULT.grow_zeroed(p, old, layout(500, 64)).unwrap();
        assert_eq!(grown.cast::<u8>().addr().get() % 64, 0);
        assert!(grown.as_ref().iter().enumerate().all(|(i, &b)| b == if i < 10 { 7 } else { 0 }));
        let none = Caps::DEFAULT.shrink(grown.cast(), layout(500, 64), layout(0, 64)).unwrap();
        assert_eq!(none.len(), 0);
    }

    let shared = std::sync::Arc::new_in([1u8; 100], Caps::INTERNAL);
    assert_eq!(shared.clone().iter().map(|&n| n as u32).sum::<u32>(), 100);
    assert_eq!(*Box::pin_in(5, Caps::INTERNAL), 5);

    drop((v, zeroed, exact, shared));
    assert_eq!(super::free_size(Caps::DEFAULT), full);
    assert!(minimum_free_size(Caps::DEFAULT) < full - 40_000);
}

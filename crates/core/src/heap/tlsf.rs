/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Two-Level Segregated Fit (M. Masmano et al., 2004): an allocator whose
 * operations take the same time however many blocks there are. Its memory may
 * be in several pieces.
 */

use core::ptr::{self, NonNull};

const WORD: usize = size_of::<usize>();
/// What every allocation is aligned to.
pub(super) const ALIGN: usize = 2 * WORD;
const MIN_BLOCK: usize = 2 * ALIGN;

// In the low bits of a block's size.
const FREE: usize = 1;
const PREV_FREE: usize = 2;
const FLAGS: usize = ALIGN - 1;

/// The header of a block is its first word, and what is allocated the rest.
/// The last word of a free block is its address, for the block after it.
#[repr(C)]
struct Block {
    size: usize,
    // Only in a free block.
    next: *mut Block,
    prev: *mut Block,
}

impl Block {
    unsafe fn of(payload: NonNull<u8>) -> *mut Block {
        unsafe { payload.as_ptr().sub(WORD).cast() }
    }

    unsafe fn payload(this: *mut Block) -> *mut u8 {
        unsafe { this.cast::<u8>().add(WORD) }
    }

    unsafe fn size(this: *mut Block) -> usize {
        unsafe { (*this).size & !FLAGS }
    }

    unsafe fn after(this: *mut Block, offset: usize) -> *mut Block {
        unsafe { this.byte_add(offset) }
    }
}

/// The sizes between two powers of two are divided into `1 << shift`, which
/// allocations are rounded up to. More waste less, but have larger tables.
pub(super) const fn shift_for(piece: usize) -> u32 {
    match piece {
        ..0x4000 => 3,
        0x4000..0x40000 => 4,
        _ => 5,
    }
}

pub(super) struct Tlsf {
    shift: u32,
    levels: usize,
    level_map: u32,
    /// A bit for each list. Those of a level are never in two words.
    list_map: *mut u32,
    lists: *mut *mut Block,
    free: usize,
    min_free: usize,
}

impl Tlsf {
    /// For pieces of up to `max_piece` bytes.
    pub const fn control_size(max_piece: usize, shift: u32) -> usize {
        let lists = (level(max_piece / ALIGN, shift) + 1) << shift;
        lists * WORD + lists.div_ceil(u32::BITS as usize) * size_of::<u32>()
    }

    /// # Safety
    /// `control` must be valid for `control_size` bytes, aligned to a word, and
    /// belong to this from now on. `shift` must be at most 5.
    pub unsafe fn new(control: *mut u8, max_piece: usize, shift: u32) -> Self {
        let levels = level(max_piece / ALIGN, shift) + 1;
        let lists = control.cast::<*mut Block>();
        unsafe {
            control.write_bytes(0, Self::control_size(max_piece, shift));
            Self {
                shift,
                levels,
                level_map: 0,
                list_map: lists.add(levels << shift).cast(),
                lists,
                free: 0,
                min_free: 0,
            }
        }
    }

    pub fn takes(&self, len: usize) -> bool {
        level(len / ALIGN, self.shift) < self.levels
    }

    /// Adds a piece of memory and returns how much of it can be allocated.
    ///
    /// # Safety
    /// The memory must be valid and belong to this from now on, and `takes`
    /// true of its length.
    pub unsafe fn add(&mut self, start: *mut u8, len: usize) -> usize {
        let skip = (start.addr() + WORD).next_multiple_of(ALIGN) - WORD - start.addr();
        // The last header, of no block, keeps the one before it from merging
        // with what comes after.
        let size = ((start.addr() + len) & !FLAGS).saturating_sub(WORD + start.addr() + skip);
        if len < skip || size < MIN_BLOCK {
            return 0;
        }
        unsafe {
            let block = start.add(skip).cast::<Block>();
            (*block).size = size;
            (*Block::after(block, size)).size = 0;
            self.free_block(block);
        }
        self.min_free += size;
        size
    }

    pub fn free_size(&self) -> usize {
        self.free
    }

    pub fn minimum_free_size(&self) -> usize {
        self.min_free
    }

    /// Takes longer the more free blocks of that size there are.
    pub fn largest_free_block(&self) -> usize {
        if self.level_map == 0 {
            return 0;
        }
        let level = self.level_map.ilog2() as usize;
        let list = self.lists_with_blocks(level).ilog2() as usize;
        let mut block = unsafe { *self.list(level, list) };
        let mut largest = 0;
        while !block.is_null() {
            unsafe {
                largest = largest.max(Block::size(block) - WORD);
                block = (*block).next;
            }
        }
        largest
    }

    pub fn allocate(&mut self, size: usize, align: usize) -> Option<NonNull<u8>> {
        let mut size = block_size(size)?;
        unsafe {
            let mut block = if align <= ALIGN {
                // All of it is allocated, so that once freed, the block is
                // found for the same size again.
                size = self.round_up(size)?;
                self.find(size)?
            } else {
                // Room for what is cut off the front to be a block.
                self.find(self.round_up(size.checked_add(align)?.checked_add(MIN_BLOCK)?)?)?
            };
            self.remove(block);
            (*block).size &= !FREE;
            (*Block::after(block, Block::size(block))).size &= !PREV_FREE;
            let payload = Block::payload(block).addr();
            let mut cut = payload.next_multiple_of(align) - payload;
            if cut > 0 && cut < MIN_BLOCK {
                cut = (payload + MIN_BLOCK).next_multiple_of(align) - payload;
            }
            let whole = Block::size(block);
            if cut > 0 {
                let rest = Block::after(block, cut);
                (*rest).size = whole - cut;
                (*block).size = cut;
                self.free_block(block);
                block = rest;
            }
            self.trim(block, size);
            self.min_free = self.min_free.min(self.free);
            NonNull::new(Block::payload(block))
        }
    }

    /// # Safety
    /// `payload` must have been allocated here, and not be used any more.
    pub unsafe fn free(&mut self, payload: NonNull<u8>) {
        unsafe { self.free_block(Block::of(payload)) };
    }

    /// How much may be used of an allocation, at least what was asked for.
    ///
    /// # Safety
    /// `payload` must be allocated here.
    pub unsafe fn usable_size(&self, payload: NonNull<u8>) -> usize {
        unsafe { Block::size(Block::of(payload)) - WORD }
    }

    /// Changes the size of an allocation without moving it, if possible.
    ///
    /// # Safety
    /// `payload` must be allocated here.
    pub unsafe fn resize(&mut self, payload: NonNull<u8>, size: usize) -> bool {
        let Some(size) = block_size(size) else { return false };
        let Some(rounded) = self.round_up(size) else { return false };
        unsafe {
            let block = Block::of(payload);
            let current = Block::size(block);
            if size > current {
                let next = Block::after(block, current);
                if (*next).size & FREE == 0 || current + Block::size(next) < size {
                    return false;
                }
                self.remove(next);
                (*block).size += Block::size(next);
                (*Block::after(block, Block::size(block))).size &= !PREV_FREE;
            }
            self.trim(block, rounded.min(Block::size(block)));
        }
        self.min_free = self.min_free.min(self.free);
        true
    }

    /// Frees what `block`, which is in use, has beyond `size`.
    unsafe fn trim(&mut self, block: *mut Block, size: usize) {
        unsafe {
            let rest = Block::size(block) - size;
            if rest >= MIN_BLOCK {
                let tail = Block::after(block, size);
                (*tail).size = rest;
                (*block).size -= rest;
                self.free_block(tail);
            }
        }
    }

    /// Merges `block`, which is in use, with the free ones around it.
    unsafe fn free_block(&mut self, mut block: *mut Block) {
        unsafe {
            let mut size = Block::size(block);
            let next = Block::after(block, size);
            if (*next).size & FREE != 0 {
                self.remove(next);
                size += Block::size(next);
            }
            if (*block).size & PREV_FREE != 0 {
                block = block.cast::<*mut Block>().sub(1).read();
                self.remove(block);
                size += Block::size(block);
            }
            // Of two blocks next to each other, only one can be free.
            (*block).size = size | FREE;
            let next = Block::after(block, size);
            next.cast::<*mut Block>().sub(1).write(block);
            (*next).size |= PREV_FREE;
            self.insert(block);
        }
    }

    /// The smallest size of a list whose blocks are all large enough.
    fn round_up(&self, size: usize) -> Option<usize> {
        let mut units = units(size);
        if units >> self.shift != 0 {
            units = units.checked_next_multiple_of(1 << (units.ilog2() - self.shift))?;
        }
        (units + 1).checked_mul(ALIGN)
    }

    /// `size` must be from `round_up`.
    unsafe fn find(&self, size: usize) -> Option<*mut Block> {
        let (mut level, list) = self.position(units(size));
        if level >= self.levels {
            return None;
        }
        let mut map = self.lists_with_blocks(level) & u32::MAX << list;
        if map == 0 {
            let levels = self.level_map & u32::MAX.checked_shl(level as u32 + 1).unwrap_or(0);
            if levels == 0 {
                return None;
            }
            level = levels.trailing_zeros() as usize;
            map = self.lists_with_blocks(level);
        }
        Some(unsafe { *self.list(level, map.trailing_zeros() as usize) })
    }

    fn position(&self, units: usize) -> (usize, usize) {
        let level = level(units, self.shift);
        let list = if level == 0 { units } else { (units >> (level - 1)) - (1 << self.shift) };
        (level, list)
    }

    fn list(&self, level: usize, list: usize) -> *mut *mut Block {
        unsafe { self.lists.add((level << self.shift) + list) }
    }

    /// The bits of `level` in `list_map`.
    fn lists_with_blocks(&self, level: usize) -> u32 {
        let first = level << self.shift;
        let word = unsafe { *self.list_map.add(first / 32) };
        word >> (first % 32) & u32::MAX >> (32 - (1 << self.shift))
    }

    unsafe fn insert(&mut self, block: *mut Block) {
        unsafe {
            let size = Block::size(block);
            let (level, list) = self.position(units(size));
            let head = self.list(level, list);
            (*block).next = *head;
            (*block).prev = ptr::null_mut();
            if !(*head).is_null() {
                (**head).prev = block;
            }
            *head = block;
            let bit = (level << self.shift) + list;
            *self.list_map.add(bit / 32) |= 1 << (bit % 32);
            self.level_map |= 1 << level;
            self.free += size;
        }
    }

    unsafe fn remove(&mut self, block: *mut Block) {
        unsafe {
            let size = Block::size(block);
            let (next, prev) = ((*block).next, (*block).prev);
            if !next.is_null() {
                (*next).prev = prev;
            }
            if !prev.is_null() {
                (*prev).next = next;
            } else {
                let (level, list) = self.position(units(size));
                *self.list(level, list) = next;
                if next.is_null() {
                    let bit = (level << self.shift) + list;
                    *self.list_map.add(bit / 32) &= !(1 << (bit % 32));
                    if self.lists_with_blocks(level) == 0 {
                        self.level_map &= !(1 << level);
                    }
                }
            }
            self.free -= size;
        }
    }
}

/// The first level has the sizes below `1 << shift` units, one to a list, and
/// each further one those up to the next power of two.
const fn level(units: usize, shift: u32) -> usize {
    if units >> shift == 0 { 0 } else { (units.ilog2() - shift) as usize + 1 }
}

/// What a block is sorted by. Without the header, or allocations of powers of
/// two would be rounded up beyond them.
fn units(size: usize) -> usize {
    size / ALIGN - 1
}

fn block_size(payload: usize) -> Option<usize> {
    Some(payload.checked_add(WORD)?.checked_next_multiple_of(ALIGN)?.max(MIN_BLOCK))
}

#[cfg(test)]
impl Tlsf {
    /// Checks the lists and a piece that starts at its first block; returns the
    /// free bytes in it.
    unsafe fn check(&self, start: *mut u8) -> usize {
        let mut free = 0;
        let mut listed = std::collections::HashSet::new();
        for level in 0..self.levels {
            let map = self.lists_with_blocks(level);
            assert_eq!(map != 0, self.level_map >> level & 1 != 0);
            for list in 0..1usize << self.shift {
                let mut block = unsafe { *self.list(level, list) };
                assert_eq!(!block.is_null(), map >> list & 1 != 0);
                let mut prev = ptr::null_mut();
                while !block.is_null() {
                    unsafe {
                        assert_eq!(self.position(units(Block::size(block))), (level, list));
                        assert_eq!((*block).prev, prev);
                        assert!((*block).size & FREE != 0 && listed.insert(block));
                        prev = block;
                        block = (*block).next;
                    }
                }
            }
        }
        unsafe {
            let mut block = start.cast::<Block>();
            let mut prev_free = false;
            while Block::size(block) != 0 {
                let size = Block::size(block);
                let is_free = (*block).size & FREE != 0;
                assert!(size >= MIN_BLOCK && Block::payload(block).addr().is_multiple_of(ALIGN));
                assert_eq!((*block).size & PREV_FREE != 0, prev_free);
                assert!(!(is_free && prev_free), "not merged");
                assert_eq!(is_free, listed.contains(&block));
                block = Block::after(block, size);
                if is_free {
                    free += size;
                    assert_eq!(*block.cast::<*mut Block>().sub(1), Block::after(block, 0).byte_sub(size));
                }
                prev_free = is_free;
            }
            assert_eq!((*block).size & PREV_FREE != 0, prev_free);
        }
        free
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heap::tests::{Memory, Random};

    const SHIFTS: [u32; 3] = [3, 4, 5];

    fn first_block(memory: &Memory) -> *mut u8 {
        let start = memory.start();
        start.map_addr(|a| (a + WORD).next_multiple_of(ALIGN) - WORD)
    }

    #[test]
    fn larger_pieces_have_more_divisions() {
        let sizes = [0, 0x3fff, 0x4000, 0x3ffff, 0x40000, 1 << 25];
        assert_eq!(sizes.map(shift_for), [3, 3, 4, 4, 5, 5]);
        // So a piece of fewer divisions never takes one that would have more.
        let levels = |piece, shift| level(piece / ALIGN, shift);
        assert!(levels(0x3fff, 3) < levels(0x4000, 3) && levels(0x3ffff, 4) < levels(0x40000, 4));
    }

    #[test]
    fn sizes_map_to_lists_in_order() {
        for shift in SHIFTS {
            let mut control = vec![0usize; Tlsf::control_size(1 << 20, shift) / WORD + 1];
            let tlsf = unsafe { Tlsf::new(control.as_mut_ptr().cast(), 1 << 20, shift) };
            let mut last = (0, 0);
            for units in 0..=(1 << 20) / ALIGN {
                let position = tlsf.position(units);
                assert!(position >= last && position.0 < tlsf.levels && position.1 < 1 << tlsf.shift);
                last = position;
            }
        }
    }

    #[test]
    fn random_operations() {
        for (seed, shift) in (1..).zip(SHIFTS) {
            let mut random = Random(seed);
            let pieces = [Memory::new(40_000, 0), Memory::new(9_000, 3), Memory::new(64, 1), Memory::new(17_001, 5)];
            let max = 40_000;
            let mut control = vec![0usize; Tlsf::control_size(max, shift).div_ceil(WORD)];
            let mut tlsf = unsafe { Tlsf::new(control.as_mut_ptr().cast(), max, shift) };
            let mut total = 0;
            let mut added = Vec::new();
            let mut live: Vec<(NonNull<u8>, usize, u8)> = Vec::new();
            for step in 0..60_000u32 {
                if step % 5_000 == 0 && added.len() < pieces.len() {
                    let piece = &pieces[added.len()];
                    let size = unsafe { tlsf.add(piece.start(), piece.len()) };
                    assert!(size > 0 && size <= piece.len());
                    total += size;
                    added.push(first_block(piece));
                }
                let fill = |p: NonNull<u8>, size: usize, value: u8| unsafe { p.as_ptr().write_bytes(value, size) };
                let verify = |&(p, size, value): &(NonNull<u8>, usize, u8)| {
                    assert!((0..size).all(|i| unsafe { *p.as_ptr().add(i) } == value));
                };
                match random.below(10) {
                    0..=4 => {
                        let size = random.size(&[16, 100, 1000, 8000]);
                        let align = 1 << random.below(10);
                        if let Some(p) = tlsf.allocate(size, align) {
                            assert_eq!(p.addr().get() % align.max(ALIGN), 0);
                            let usable = unsafe { tlsf.usable_size(p) };
                            assert!(usable >= size && pieces.iter().any(|m| m.contains(p.as_ptr(), usable)));
                            fill(p, size, step as u8);
                            live.push((p, size, step as u8));
                        }
                    }
                    5 | 6 if !live.is_empty() => {
                        let n = random.below(live.len());
                        let (p, size, value) = live[n];
                        let new = 1 + random.below(2 * size);
                        if unsafe { tlsf.resize(p, new) } {
                            verify(&(p, size.min(new), value));
                            fill(p, new, value);
                            live[n].1 = new;
                        } else {
                            assert!(new > size);
                        }
                    }
                    _ if !live.is_empty() => {
                        let block = live.swap_remove(random.below(live.len()));
                        verify(&block);
                        unsafe { tlsf.free(block.0) };
                    }
                    _ => {}
                }
                if step % 97 == 0 {
                    live.iter().for_each(verify);
                    let free: usize = added.iter().map(|&start| unsafe { tlsf.check(start) }).sum();
                    assert_eq!(free, tlsf.free_size());
                    assert!(tlsf.minimum_free_size() <= free);
                }
            }
            for (p, ..) in live {
                unsafe { tlsf.free(p) };
            }
            added.iter().for_each(|&start| assert!(unsafe { tlsf.check(start) } > 0));
            assert_eq!(tlsf.free_size(), total);
            assert!(tlsf.largest_free_block() > 39_900);
        }
    }

    #[test]
    fn a_freed_block_is_reused_for_the_same_size() {
        for shift in SHIFTS {
            for size in [1, 24, 100, 333, 1000, 4095, 4096, 4097, 4600, 5000] {
                let memory = Memory::new(64_000, 8);
                let mut control = vec![0usize; Tlsf::control_size(64_000, shift).div_ceil(WORD)];
                let mut tlsf = unsafe { Tlsf::new(control.as_mut_ptr().cast(), 64_000, shift) };
                unsafe { tlsf.add(memory.start(), memory.len()) };
                // Kept apart, so that they do not merge.
                let mut blocks: Vec<_> =
                    (0..6).map(|_| (tlsf.allocate(size, 1).unwrap(), tlsf.allocate(40, 1).unwrap()).0).collect();
                blocks.iter().for_each(|&p| unsafe { tlsf.free(p) });
                let mut again: Vec<_> = (0..6).map(|_| tlsf.allocate(size, 1).unwrap()).collect();
                blocks.sort();
                again.sort();
                assert_eq!(again, blocks, "{shift} {size}");
            }
        }
    }

    #[test]
    fn sizes_are_rounded_up_by_less_than_a_division() {
        let memory = Memory::new(40_000, 0);
        for shift in SHIFTS {
            let mut control = vec![0usize; Tlsf::control_size(40_000, shift).div_ceil(WORD)];
            let mut tlsf = unsafe { Tlsf::new(control.as_mut_ptr().cast(), 40_000, shift) };
            unsafe { tlsf.add(memory.start(), memory.len()) };
            for size in 1..10_000 {
                let p = tlsf.allocate(size, 1).unwrap();
                let extra = unsafe { tlsf.usable_size(p) } - size;
                assert!(extra < MIN_BLOCK + (size >> shift), "{size} {extra}");
                assert!(!size.is_power_of_two() || size < MIN_BLOCK || extra < ALIGN, "{size} {extra}");
                unsafe { tlsf.free(p) };
            }
        }
    }

    #[test]
    fn impossible_requests() {
        let memory = Memory::new(4096, 0);
        let mut control = vec![0usize; Tlsf::control_size(4096, 3).div_ceil(WORD)];
        let mut tlsf = unsafe { Tlsf::new(control.as_mut_ptr().cast(), 4096, 3) };
        assert!(tlsf.allocate(1, 1).is_none());
        assert_eq!(tlsf.largest_free_block(), 0);
        assert_eq!(unsafe { tlsf.add(memory.start(), 3) }, 0);
        assert_eq!(unsafe { tlsf.add(memory.start(), MIN_BLOCK) }, 0);
        let total = unsafe { tlsf.add(memory.start(), memory.len()) };
        for size in [total, 4096, 1 << 20, isize::MAX as usize, usize::MAX] {
            assert!(tlsf.allocate(size, 1).is_none());
        }
        assert!(tlsf.allocate(1, 1 << 40).is_none());
        let p = tlsf.allocate(8, 8).unwrap();
        assert!(unsafe { !tlsf.resize(p, usize::MAX) && !tlsf.resize(p, 4096) });
        unsafe { tlsf.free(p) };
        assert_eq!(tlsf.free_size(), total);
    }

    /// With the 4-byte words of a 32-bit target.
    fn control_size_32(piece: usize, shift: u32) -> usize {
        let lists = (level(piece / 8, shift) + 1) << shift;
        lists * 4 + lists.div_ceil(32) * 4
    }

    #[test]
    fn control_fits_the_estimate() {
        let sizes = [8 << 10, (256 << 10) - 1, 8 << 20];
        assert_eq!(sizes.map(|size| control_size_32(size, shift_for(size))), [300, 792, 2244]);
    }

    /// How much of a piece is what was asked for, on average, when an
    /// allocation fails. The control data is taken off.
    fn utilization(piece: usize, shift: u32, size: impl Fn(&mut Random) -> usize) -> f64 {
        let (mut sum, mut failures) = (0, 0);
        for seed in 1..=3 {
            let mut random = Random(seed);
            let memory = Memory::new(piece, 0);
            let mut control = vec![0usize; Tlsf::control_size(piece, shift).div_ceil(WORD)];
            let mut tlsf = unsafe { Tlsf::new(control.as_mut_ptr().cast(), piece, shift) };
            unsafe { tlsf.add(memory.start(), memory.len()) };
            let mut live = Vec::new();
            let mut requested = 0;
            for _ in 0..40_000 {
                let size = size(&mut random);
                while tlsf.allocate(size, 1).map(|p| live.push((p, size))).is_none() {
                    failures += 1;
                    sum += requested;
                    let (p, size) = live.swap_remove(random.below(live.len()));
                    unsafe { tlsf.free(p) };
                    requested -= size;
                }
                requested += size;
            }
        }
        (sum as f64 / failures as f64 - control_size_32(piece, shift) as f64) / piece as f64
    }

    #[test]
    fn divisions_suit_the_piece() {
        for piece in [8 << 10, 16 << 10, 64 << 10, 255 << 10, 1 << 20, 8 << 20] {
            let limits = [piece / 1024, piece / 128, piece / 32].map(|limit| limit.max(32));
            let used = SHIFTS.map(|shift| utilization(piece, shift, |random| random.size(&limits)));
            println!("{:>5} KB: 8, 16 and 32 divisions use {used:.4?}", piece >> 10);
            let best = used.into_iter().fold(0.0, f64::max);
            assert!(used[shift_for(piece) as usize - 3] > best - 0.02);
        }
    }
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::alloc::Layout;
use core::ptr::{self, NonNull};

use super::tlsf::{ALIGN, Tlsf, shift_for};
use super::{Caps, HeapRegion};

/// What is behind the lock of the heap. Spaces and pieces are in internal
/// memory, and never removed.
pub(super) struct State {
    spaces: *mut Space,
    pieces: *mut Piece,
}

unsafe impl Send for State {}

/// The regions that are alike.
struct Space {
    next: *mut Space,
    caps: Caps,
    cache_line: usize,
    total: usize,
    tlsf: Tlsf,
}

struct Piece {
    next: *mut Piece,
    start: usize,
    end: usize,
    space: *mut Space,
}

const _: () = assert!(align_of::<Space>() <= ALIGN && align_of::<Piece>() <= align_of::<Space>());
const _: () = assert!(size_of::<Piece>().is_multiple_of(align_of::<Space>()));

impl Space {
    fn has(&self, caps: Caps) -> bool {
        self.caps.contains(caps - Caps::CACHE_ALIGNED)
    }

    fn fit(&self, caps: Caps, layout: Layout) -> Option<(usize, usize)> {
        if caps.contains(Caps::CACHE_ALIGNED) {
            let size = layout.size().checked_next_multiple_of(self.cache_line)?;
            Some((size, layout.align().max(self.cache_line)))
        } else {
            Some((layout.size(), layout.align()))
        }
    }
}

unsafe fn append<T>(mut link: *mut *mut T, item: *mut T, next: impl Fn(*mut T) -> *mut *mut T) {
    unsafe {
        while !(*link).is_null() {
            link = next(*link);
        }
        *link = item;
    }
}

impl State {
    pub const fn new() -> Self {
        Self { spaces: ptr::null_mut(), pieces: ptr::null_mut() }
    }

    fn spaces(&mut self) -> impl Iterator<Item = &mut Space> {
        let mut next = self.spaces;
        core::iter::from_fn(move || {
            let space = unsafe { next.as_mut() }?;
            next = space.next;
            Some(space)
        })
    }

    fn space_of(&mut self, p: NonNull<u8>) -> &mut Space {
        let addr = p.addr().get();
        let mut piece = self.pieces;
        while let Some(found) = unsafe { piece.as_ref() } {
            if (found.start..found.end).contains(&addr) {
                return unsafe { &mut *found.space };
            }
            piece = found.next;
        }
        panic!("{p:p} is not from the heap");
    }

    pub unsafe fn add(&mut self, region: HeapRegion) -> Option<()> {
        let HeapRegion { start, len, caps, cache_line } = region;
        assert!(cache_line.is_power_of_two() && !caps.contains(Caps::CACHE_ALIGNED));
        let alike = self.spaces().find(|s| s.caps == caps && s.cache_line == cache_line && s.tlsf.takes(len));
        let alike = alike.map_or(ptr::null_mut(), ptr::from_mut);
        let shift = shift_for(len);
        let mut own = size_of::<Piece>();
        if alike.is_null() {
            own += size_of::<Space>() + Tlsf::control_size(len, shift);
        }

        let internal = caps.contains(Caps::INTERNAL);
        let (data, used) = if internal {
            let skip = start.align_offset(ALIGN);
            let used = skip.checked_add(own).filter(|&used| used < len)?;
            (unsafe { start.add(skip) }, used)
        } else {
            let layout = Layout::from_size_align(own, ALIGN).ok()?;
            (self.allocate(Caps::INTERNAL, layout, usize::MAX)?.as_ptr(), 0)
        };

        unsafe {
            let piece = data.cast::<Piece>();
            let space = if alike.is_null() { piece.add(1).cast::<Space>() } else { alike };
            if alike.is_null() {
                let tlsf = Tlsf::new(space.add(1).cast(), len, shift);
                space.write(Space { next: ptr::null_mut(), caps, cache_line, total: 0, tlsf });
            }
            let added = (*space).tlsf.add(start.add(used), len - used);
            if added == 0 {
                if !internal {
                    self.free(NonNull::new_unchecked(data));
                }
                return None;
            }
            (*space).total += added;
            piece.write(Piece { next: ptr::null_mut(), start: start.addr(), end: start.addr() + len, space });
            append(&mut self.pieces, piece, |p| &raw mut (*p).next);
            if alike.is_null() {
                append(&mut self.spaces, space, |s| &raw mut (*s).next);
            }
        }
        Some(())
    }

    /// From the spaces that have `caps`. If those name neither `INTERNAL` nor
    /// `EXTERNAL`, those that are `EXTERNAL` come first for `large` bytes or
    /// more, and last for less.
    pub fn allocate(&mut self, caps: Caps, layout: Layout, large: usize) -> Option<NonNull<u8>> {
        let mut try_spaces = |external: Option<bool>| {
            self.spaces()
                .filter(|s| s.has(caps) && external.is_none_or(|e| s.caps.contains(Caps::EXTERNAL) == e))
                .find_map(|s| {
                    let (size, align) = s.fit(caps, layout)?;
                    s.tlsf.allocate(size, align)
                })
        };
        if caps.intersects(Caps::INTERNAL | Caps::EXTERNAL) {
            return try_spaces(None);
        }
        let external_first = layout.size() >= large;
        try_spaces(Some(external_first)).or_else(|| try_spaces(Some(!external_first)))
    }

    pub unsafe fn resize(&mut self, p: NonNull<u8>, caps: Caps, layout: Layout) -> bool {
        let space = self.space_of(p);
        let Some((size, align)) = space.fit(caps, layout) else { return false };
        p.addr().get().is_multiple_of(align) && unsafe { space.tlsf.resize(p, size) }
    }

    #[cfg_attr(not(target_os = "none"), allow(dead_code))]
    pub unsafe fn usable_size(&mut self, p: NonNull<u8>) -> usize {
        unsafe { self.space_of(p).tlsf.usable_size(p) }
    }

    pub unsafe fn free(&mut self, p: NonNull<u8>) {
        unsafe { self.space_of(p).tlsf.free(p) };
    }

    pub fn free_size(&mut self, caps: Caps) -> usize {
        self.spaces().filter(|s| s.has(caps)).map(|s| s.tlsf.free_size()).sum()
    }

    pub fn minimum_free_size(&mut self, caps: Caps) -> usize {
        self.spaces().filter(|s| s.has(caps)).map(|s| s.tlsf.minimum_free_size()).sum()
    }

    pub fn largest_free_block(&mut self, caps: Caps) -> usize {
        self.spaces().filter(|s| s.has(caps)).map(|s| s.tlsf.largest_free_block()).max().unwrap_or(0)
    }

    pub fn total_size(&mut self, caps: Caps) -> usize {
        self.spaces().filter(|s| s.has(caps)).map(|s| s.total).sum()
    }

    #[cfg(test)]
    pub fn spaces_count(&mut self) -> usize {
        self.spaces().count()
    }
}

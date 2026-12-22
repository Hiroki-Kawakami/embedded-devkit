/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::alloc::Global;
use alloc::vec::Vec;
use core::alloc::Allocator;

use crate::effect::Shape;

struct Entry<A: Allocator> {
    shape: Shape,
    data: Vec<u8, A>,
    frame: u32,
}

/// The masks of corners, shadows and rings, each in memory of its own and up to
/// `limit` bytes together. The one not used for longest is freed first. A mask
/// stays valid until the next `begin_frame`; a frame's masks must fit the limit.
pub struct MaskCache<A: Allocator + Clone = Global> {
    entries: Vec<Entry<A>, A>,
    limit: usize,
    used: usize,
    frame: u32,
    made: u32,
}

impl MaskCache<Global> {
    pub fn new(limit: usize) -> Self {
        Self::new_in(limit, Global)
    }
}

impl<A: Allocator + Clone> MaskCache<A> {
    pub fn new_in(limit: usize, alloc: A) -> Self {
        Self { entries: Vec::new_in(alloc), limit, used: 0, frame: 0, made: 0 }
    }

    /// Bytes that the masks take now.
    pub fn used(&self) -> usize {
        self.used
    }

    /// Masks made so far, for measuring misses.
    pub fn made(&self) -> u32 {
        self.made
    }

    pub fn begin_frame(&mut self) {
        self.frame = self.frame.wrapping_add(1);
    }

    /// `None` when the frame's masks leave no room for it.
    pub(crate) fn get(&mut self, shape: Shape) -> Option<*const u8> {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.shape == shape) {
            entry.frame = self.frame;
            return Some(entry.data.as_ptr());
        }
        let len = shape.len();
        if len > self.limit {
            return None;
        }
        let mut data = loop {
            if self.used + len <= self.limit
                && let Some(data) = self.zeros(len)
            {
                break data;
            }
            self.free_oldest()?;
        };
        let mut line = self.zeros(shape.line())?;
        shape.make(&mut data, &mut line);
        self.made = self.made.wrapping_add(1);
        self.used += len;
        let mask = data.as_ptr();
        self.entries.push(Entry { shape, data, frame: self.frame });
        Some(mask)
    }

    fn zeros(&self, len: usize) -> Option<Vec<u8, A>> {
        let mut data = Vec::new_in(self.entries.allocator().clone());
        data.try_reserve_exact(len).ok()?;
        data.resize(len, 0);
        Some(data)
    }

    /// `None` when every mask is one of this frame.
    fn free_oldest(&mut self) -> Option<()> {
        let age = |e: &Entry<A>| self.frame.wrapping_sub(e.frame);
        let (oldest, _) = self.entries.iter().enumerate().filter(|(_, e)| age(e) != 0).max_by_key(|(_, e)| age(e))?;
        self.used -= self.entries.swap_remove(oldest).data.len();
        Some(())
    }
}

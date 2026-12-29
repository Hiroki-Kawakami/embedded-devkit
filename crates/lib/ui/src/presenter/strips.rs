/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::any::Any;
use core::ops::DerefMut;

use devkit::heap::Caps;
use devkit_gfx::{ImageFormat, Rect};

use super::{MAX_LANES, STRIPS_PER_LANE};
use crate::error::{Error, Result};

#[repr(C, align(64))]
#[derive(Clone, Copy)]
struct Line([u8; 64]);

#[derive(Clone, Copy)]
struct Block {
    ptr: *mut u8,
    len: usize,
}

/// The memory a presenter draws strips in, handed over with `set_strips`.
pub struct Strips {
    memory: Box<dyn Any + Send>,
    /// Aligned to `Line`.
    blocks: Vec<Block>,
}

unsafe impl Send for Strips {}

pub(crate) type LaneBuffers = [[*mut u8; STRIPS_PER_LANE]; MAX_LANES];

impl Strips {
    /// `memory` in one piece. The accelerator has to reach it.
    pub fn new<M: DerefMut<Target = [u8]> + Send + 'static>(memory: M) -> Self {
        let mut memory = Box::new(memory);
        let bytes: &mut [u8] = &mut memory;
        let offset = bytes.as_ptr().align_offset(size_of::<Line>()).min(bytes.len());
        let block = Block { ptr: unsafe { bytes.as_mut_ptr().add(offset) }, len: bytes.len() - offset };
        Self { memory, blocks: Vec::from([block]) }
    }

    /// `count` blocks of `bytes` from the heap, freed with the value.
    pub fn allocate(count: usize, bytes: usize, caps: Caps) -> Result<Self> {
        let lines = bytes / size_of::<Line>();
        let mut memory: Vec<Vec<Line, Caps>> = Vec::with_capacity(count);
        for _ in 0..count {
            let mut block = Vec::new_in(caps);
            block.try_reserve_exact(lines).map_err(|_| Error::NoMemory)?;
            block.resize(lines, Line([0; 64]));
            memory.push(block);
        }
        let blocks = memory.iter_mut().map(|m| Block { ptr: m.as_mut_ptr().cast(), len: lines * size_of::<Line>() }).collect();
        Ok(Self { memory: Box::new(memory), blocks })
    }

    /// Gives back what `new` took, if it was an `M`.
    pub fn into_inner<M: 'static>(self) -> Option<M> {
        self.memory.downcast::<M>().ok().map(|m| *m)
    }

    /// Buffers for `lanes`, all of the returned size.
    pub(crate) fn buffers(&self, lanes: usize) -> (LaneBuffers, usize) {
        let mut buffers = [[core::ptr::null_mut(); STRIPS_PER_LANE]; MAX_LANES];
        let count = lanes.min(MAX_LANES) * STRIPS_PER_LANE;
        if self.blocks.is_empty() {
            return (buffers, 0);
        }
        let parts = count.div_ceil(self.blocks.len()).max(1);
        let smallest = self.blocks.iter().map(|b| b.len).min().unwrap_or(0);
        let size = smallest / parts / size_of::<Line>() * size_of::<Line>();
        for (i, buffer) in buffers.iter_mut().flatten().take(count).enumerate() {
            // Those of a lane are in different blocks where possible.
            let block = self.blocks[i % self.blocks.len()];
            *buffer = unsafe { block.ptr.add(i / self.blocks.len() * size) };
        }
        (buffers, size)
    }
}

/// Whole runs of this many columns and rows from the origin.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Grid {
    pub columns: i16,
    pub rows: i16,
}

fn floor_to(v: i16, step: i16) -> i16 {
    v.div_euclid(step) * step
}

fn ceil_to(v: i16, step: i16) -> i16 {
    floor_to(v + step - 1, step)
}

impl Grid {
    /// The smallest rectangle on the grid that holds `rect`.
    pub(crate) fn around(self, rect: Rect) -> Rect {
        let (left, top) = (floor_to(rect.x, self.columns), floor_to(rect.y, self.rows));
        let (right, bottom) = (ceil_to(rect.right(), self.columns), ceil_to(rect.bottom(), self.rows));
        Rect::new(left, top, right - left, bottom - top)
    }

    /// The largest rectangle on the grid inside `rect`.
    pub(crate) fn inside(self, rect: Rect) -> Rect {
        let (left, top) = (ceil_to(rect.x, self.columns), ceil_to(rect.y, self.rows));
        let (right, bottom) = (floor_to(rect.right(), self.columns), floor_to(rect.bottom(), self.rows));
        Rect::new(left, top, (right - left).max(0), (bottom - top).max(0))
    }
}

/// Strips of `area`, which lies on `grid`, row by row from the top: whole
/// cells of `grid` each, split across where a run of its rows that wide does
/// not fit one buffer.
pub(crate) fn cut(area: Rect, format: ImageFormat, buffer_bytes: usize, grid: Grid, out: &mut Vec<Rect, Caps>) -> Result<()> {
    if area.is_empty() {
        return Ok(());
    }
    let widest = floor_to((buffer_bytes / (format.row_bytes(1) * grid.rows as usize)).min(i16::MAX as usize) as i16, grid.columns);
    if widest == 0 {
        return Err(Error::InvalidArgument);
    }
    let columns = (area.w + widest - 1) / widest;
    let w = ceil_to((area.w + columns - 1) / columns, grid.columns);
    let rows = floor_to((buffer_bytes / format.row_bytes(w as usize)).min(i16::MAX as usize) as i16, grid.rows);
    let mut y = area.y;
    while y < area.bottom() {
        let h = rows.min(area.bottom() - y);
        let mut x = area.x;
        while x < area.right() {
            let tile = w.min(area.right() - x);
            out.push(Rect::new(x, y, tile, h));
            x += tile;
        }
        y += h;
    }
    Ok(())
}

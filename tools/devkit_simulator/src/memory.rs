/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The memories of the machine, which harts and devices share.
 */

use std::alloc::{Layout, alloc_zeroed, dealloc, handle_alloc_error};
use std::ptr;

pub const PAGE_BITS: u32 = 12;
pub const PAGE_SIZE: usize = 1 << PAGE_BITS;
const PAGES: usize = 1 << (32 - PAGE_BITS);

struct Region {
    start: u32,
    data: *mut u8,
    layout: Layout,
}

impl Region {
    fn len(&self) -> usize {
        self.layout.size()
    }
}

/// For each page of the address space, what to add to an address in it for its
/// place in the host's memory. 0 if there is none.
type Table = Box<[usize]>;

pub struct Memory {
    regions: Vec<Region>,
    readable: Table,
    writable: Table,
}

// The memory is raw, and accessed as that of hardware is: harts use atomics,
// and devices rely on the program to synchronize.
unsafe impl Send for Memory {}
unsafe impl Sync for Memory {}

fn table() -> Table {
    vec![0; PAGES].into_boxed_slice()
}

impl Memory {
    pub fn new() -> Self {
        Self { regions: Vec::new(), readable: table(), writable: table() }
    }

    /// Zeroed memory. Harts can only write to it if it is `writable`.
    pub fn add(&mut self, start: u32, len: usize, writable: bool) -> Result<(), String> {
        let end = start as usize + len;
        if len == 0 || !(start as usize | len).is_multiple_of(PAGE_SIZE) || end > 1 << 32 {
            return Err(format!("memory {start:#x}..{end:#x} is not made of pages of {PAGE_SIZE:#x} bytes"));
        }
        if self.regions.iter().any(|r| (r.start as usize) < end && (start as usize) < r.start as usize + r.len()) {
            return Err(format!("memory {start:#x}..{end:#x} overlaps another"));
        }
        let layout = Layout::from_size_align(len, PAGE_SIZE).map_err(|e| e.to_string())?;
        let data = unsafe { alloc_zeroed(layout) };
        if data.is_null() {
            handle_alloc_error(layout);
        }
        let bias = data.expose_provenance().wrapping_sub(start as usize);
        for page in start as usize >> PAGE_BITS..end >> PAGE_BITS {
            self.readable[page] = bias;
            if writable {
                self.writable[page] = bias;
            }
        }
        self.regions.push(Region { start, data, layout });
        Ok(())
    }

    pub(crate) fn readable(&self) -> *const usize {
        self.readable.as_ptr()
    }

    pub(crate) fn writable(&self) -> *const usize {
        self.writable.as_ptr()
    }

    /// Where `len` bytes at `address` are, if they are in one memory.
    pub fn find(&self, address: u32, len: usize) -> Option<*mut u8> {
        let region = self.regions.iter().find(|r| address >= r.start && ((address - r.start) as usize) < r.len())?;
        let offset = (address - region.start) as usize;
        (len <= region.len() - offset).then(|| unsafe { region.data.add(offset) })
    }

    pub fn read(&self, address: u32, out: &mut [u8]) -> Option<()> {
        let from = self.find(address, out.len())?;
        unsafe { ptr::copy(from, out.as_mut_ptr(), out.len()) };
        Some(())
    }

    /// Whether or not harts can write there.
    pub fn write(&self, address: u32, data: &[u8]) -> Option<()> {
        let to = self.find(address, data.len())?;
        unsafe { ptr::copy(data.as_ptr(), to, data.len()) };
        Some(())
    }
}

impl Default for Memory {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Memory {
    fn drop(&mut self) {
        for region in &self.regions {
            unsafe { dealloc(region.data, region.layout) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_only_what_is_in_one_memory() {
        let mut memory = Memory::new();
        memory.add(0x1000, 0x1000, true).unwrap();
        memory.add(0x2000, 0x1000, false).unwrap();
        assert!(memory.find(0x0fff, 1).is_none());
        assert!(memory.find(0x1fff, 1).is_some());
        assert!(memory.find(0x1fff, 2).is_none());
        assert!(memory.find(0x3000, 1).is_none());
        assert!(memory.add(0x2000, 0x1000, true).is_err());
        assert!(memory.add(0x4000, 0x10, true).is_err());
    }

    #[test]
    fn reads_what_was_written() {
        let mut memory = Memory::new();
        memory.add(0xffff_f000, 0x1000, true).unwrap();
        memory.write(0xffff_fffc, &[1, 2, 3, 4]).unwrap();
        let mut out = [0; 4];
        memory.read(0xffff_fffc, &mut out).unwrap();
        assert_eq!(out, [1, 2, 3, 4]);
    }
}

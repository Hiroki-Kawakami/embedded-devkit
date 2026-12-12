/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The part of a bootloader common to every SoC: loading the application image
 * made by tools/devkit_cli/image.py.
 */

#![cfg_attr(not(test), no_std)]

use core::mem::MaybeUninit;
use core::ops::Range;

const MAGIC: u32 = u32::from_le_bytes(*b"DKIM");
const MAX_SEGMENTS: usize = 20;

/// The entry point of an application that was loaded into RAM along with the
/// bootloader, which the CLI writes into the bootloader's image; 0 in the one
/// stored in the flash. In `.data`, which has its initial value in the image,
/// unlike `.bss`.
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = ".data.devkit_preloaded"))]
static PRELOADED_ENTRY: u32 = 0;

/// The entry point of the application, if it was loaded along with the
/// bootloader rather than to be loaded from the flash.
pub fn preloaded() -> Option<usize> {
    // Volatile, or the compiler would take the value it was given here.
    let entry = unsafe { (&raw const PRELOADED_ENTRY).read_volatile() };
    (entry != 0).then_some(entry as usize)
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Header {
    magic: u32,
    entry: u32,
    count: u32,
    reserved: u32,
    segments: [Segment; MAX_SEGMENTS],
}

const _: () = assert!(size_of::<Header>() == 256);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Segment {
    pub address: u32,
    /// From the start of the image.
    pub offset: u32,
    pub size: u32,
}

/// What a SoC's bootloader implements.
pub trait Soc {
    /// Copies `len` bytes at `offset` in the application image to `dst`.
    ///
    /// # Safety
    /// `dst` must be valid for writes of `len` bytes.
    unsafe fn read(&mut self, offset: usize, dst: *mut u8, len: usize);

    /// Makes a segment that executes in place readable at its address. Returns
    /// false if it cannot be.
    fn map(&mut self, segment: &Segment) -> bool;
}

pub struct Layout {
    pub xip: &'static [Range<usize>],
    pub ram: &'static [Range<usize>],
    /// What the running bootloader occupies, its stack included.
    pub bootloader: Range<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Error {
    /// The partition table is damaged, or has no application.
    PartitionTable = 1,
    /// There is no application image.
    NoImage = 2,
    /// The header is damaged, or a segment is in no memory.
    BadImage = 3,
    /// A segment would overwrite the bootloader.
    Overlap = 4,
    /// The flash, or a segment through `Soc::map`, cannot be mapped.
    Map = 5,
}

/// Loads the application and returns its entry point. Nothing is written
/// unless every segment can be.
///
/// # Safety
/// The memory of `layout.ram` outside `layout.bootloader` must be unused.
pub unsafe fn load(soc: &mut impl Soc, layout: &Layout) -> Result<usize, Error> {
    let mut header = MaybeUninit::<Header>::uninit();
    let header = unsafe {
        soc.read(0, header.as_mut_ptr().cast(), size_of::<Header>());
        header.assume_init()
    };
    if header.magic != MAGIC {
        return Err(Error::NoImage);
    }
    let segments = header.segments.get(..header.count as usize).ok_or(Error::BadImage)?;

    for segment in segments {
        if in_place(segment, layout)? && !soc.map(segment) {
            return Err(Error::Map);
        }
    }
    for segment in segments {
        if !in_place(segment, layout)? {
            let dst = core::ptr::with_exposed_provenance_mut(segment.address as usize);
            unsafe { soc.read(segment.offset as usize, dst, segment.size as usize) };
        }
    }
    Ok(header.entry as usize)
}

/// Whether the segment executes in place rather than being copied.
fn in_place(segment: &Segment, layout: &Layout) -> Result<bool, Error> {
    let start = segment.address as usize;
    let end = start.checked_add(segment.size as usize).ok_or(Error::BadImage)?;
    let inside = |memories: &[Range<usize>]| memories.iter().any(|m| m.start <= start && end <= m.end);

    if inside(layout.xip) {
        Ok(true)
    } else if !inside(layout.ram) {
        Err(Error::BadImage)
    } else if start < layout.bootloader.end && layout.bootloader.start < end {
        Err(Error::Overlap)
    } else {
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(clippy::single_range_in_vec_init)]
    const LAYOUT: Layout = Layout {
        xip: &[0x1000..0x2000],
        ram: &[0x4000..0x8000],
        bootloader: 0x7000..0x8000,
    };

    struct Fake {
        header: Header,
        mappable: bool,
        mapped: Vec<u32>,
        copied: Vec<(usize, usize, usize)>,
    }

    impl Soc for Fake {
        unsafe fn read(&mut self, offset: usize, dst: *mut u8, len: usize) {
            if offset == 0 {
                let header: *const Header = &self.header;
                unsafe { dst.copy_from_nonoverlapping(header.cast(), len) };
            } else {
                self.copied.push((offset, dst.addr(), len));
            }
        }

        fn map(&mut self, segment: &Segment) -> bool {
            self.mapped.push(segment.address);
            self.mappable
        }
    }

    fn image(segments: &[(u32, u32, u32)]) -> Fake {
        let mut table = [Segment { address: 0, offset: 0, size: 0 }; MAX_SEGMENTS];
        for (entry, &(address, offset, size)) in table.iter_mut().zip(segments) {
            *entry = Segment { address, offset, size };
        }
        let count = segments.len() as u32;
        let header = Header { magic: MAGIC, entry: 0x4101, count, reserved: 0, segments: table };
        Fake { header, mappable: true, mapped: Vec::new(), copied: Vec::new() }
    }

    fn load(soc: &mut Fake) -> Result<usize, Error> {
        unsafe { super::load(soc, &LAYOUT) }
    }

    #[test]
    fn maps_and_copies() {
        let mut soc = image(&[(0x1100, 0x100, 0x200), (0x4000, 0x300, 0x3000)]);
        assert_eq!(load(&mut soc), Ok(0x4101));
        assert_eq!(soc.mapped, [0x1100]);
        assert_eq!(soc.copied, [(0x300, 0x4000, 0x3000)]);
    }

    #[test]
    fn rejects_without_copying() {
        for (segment, error) in [
            ((0x6fff, 0x300, 2), Error::Overlap),
            ((0x3fff, 0x300, 2), Error::BadImage),
            ((0x7fff, 0x300, 2), Error::BadImage),
            ((0x9000, 0x300, 4), Error::BadImage),
        ] {
            let mut soc = image(&[(0x4000, 0x200, 0x10), segment]);
            assert_eq!(load(&mut soc), Err(error));
            assert!(soc.copied.is_empty());
        }
    }

    #[test]
    fn rejects_bad_headers() {
        let mut soc = image(&[]);
        soc.header.magic = 0xffff_ffff;
        assert_eq!(load(&mut soc), Err(Error::NoImage));

        let mut soc = image(&[]);
        soc.header.count = MAX_SEGMENTS as u32 + 1;
        assert_eq!(load(&mut soc), Err(Error::BadImage));

        let mut soc = image(&[(0x1100, 0x100, 4)]);
        soc.mappable = false;
        assert_eq!(load(&mut soc), Err(Error::Map));
    }
}

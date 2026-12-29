/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Bytes of a medium, by way of a few pages in memory or straight. What is
 * written to a page is on the medium after `flush`, or earlier.
 */

use alloc::vec::Vec;
use core::ops::Range;

use devkit::device::block::Session;
use devkit::{IoBuffer, IoSlice};

use crate::{Error, ReadBuffer, Result, WriteBuffer};

const PAGE: usize = 4096;
const PAGES: usize = 4;
/// The most to transfer at once for memory that the device cannot use.
const BOUNCE: usize = 32 * 1024;

struct Page {
    /// Of the medium. `None` while it is not read yet.
    start: Option<u64>,
    len: usize,
    used: u32,
    /// What the medium does not have yet.
    dirty: Range<usize>,
    buffer: IoBuffer,
}

/// Bytes of the volume that have copies after them, each as long.
pub struct Mirror {
    pub range: Range<u64>,
    pub copies: u64,
}

pub struct Storage {
    session: Option<Session>,
    /// Where the volume starts, which offsets are from.
    pub start: u64,
    pub mirror: Option<Mirror>,
    block: usize,
    /// The bytes of the medium.
    end: u64,
    pages: Vec<Page>,
    clock: u32,
}

impl Storage {
    pub fn new(session: Session) -> Result<Self> {
        let info = *session.info();
        if !(512..=PAGE).contains(&info.block_size) || !info.block_size.is_power_of_two() {
            return Err(Error::Unsupported);
        }
        let end = info.blocks.saturating_mul(info.block_size as u64);
        Ok(Self {
            session: Some(session),
            start: 0,
            mirror: None,
            block: info.block_size,
            end,
            pages: Vec::new(),
            clock: 0,
        })
    }

    pub fn block_size(&self) -> usize {
        self.block
    }

    /// From the start of the volume to the end of the medium.
    pub fn len(&self) -> u64 {
        self.end.saturating_sub(self.start)
    }

    pub fn close(&mut self) {
        self.session = None;
        self.pages = Vec::new();
    }

    pub fn session(&self) -> Result<&Session> {
        self.session.as_ref().filter(|session| !session.is_removed()).ok_or(Error::Removed)
    }

    fn find(&self, at: u64) -> Option<usize> {
        self.pages.iter().position(|page| page.start.is_some_and(|start| (start..start + page.len as u64).contains(&at)))
    }

    fn touch(&mut self, index: usize, at: u64) -> Range<usize> {
        self.clock = self.clock.wrapping_add(1);
        let page = &mut self.pages[index];
        page.used = self.clock;
        (at - page.start.unwrap_or(at)) as usize..page.len
    }

    /// The bytes from `offset` to the end of their page, if that is in memory.
    pub fn cached(&mut self, offset: u64) -> Option<&[u8]> {
        let at = self.start.checked_add(offset)?;
        let index = self.find(at)?;
        let range = self.touch(index, at);
        Some(&self.pages[index].buffer[range])
    }

    /// Up to `len` bytes from `offset` on to change, if their page is in memory.
    pub fn cached_mut(&mut self, offset: u64, len: usize) -> Option<&mut [u8]> {
        let at = self.start.checked_add(offset)?;
        let index = self.find(at)?;
        let mut range = self.touch(index, at);
        range.end = range.end.min(range.start + len);
        let page = &mut self.pages[index];
        page.dirty = if page.dirty.is_empty() {
            range.clone()
        } else {
            page.dirty.start.min(range.start)..page.dirty.end.max(range.end)
        };
        Some(&mut page.buffer[range])
    }

    /// As `cached`, after reading the page if need be.
    pub async fn page(&mut self, offset: u64) -> Result<&[u8]> {
        self.session()?;
        let at = self.start.checked_add(offset).filter(|at| *at < self.end).ok_or(Error::InvalidData)?;
        let index = match self.find(at) {
            Some(index) => index,
            None => self.load(at - at % PAGE as u64).await?,
        };
        let range = self.touch(index, at);
        Ok(&self.pages[index].buffer[range])
    }

    async fn load(&mut self, start: u64) -> Result<usize> {
        let index = if self.pages.len() < PAGES
            && let Ok(buffer) = IoBuffer::new(PAGE)
        {
            self.pages.push(Page { start: None, len: 0, used: 0, dirty: 0..0, buffer });
            self.pages.len() - 1
        } else {
            let clock = self.clock;
            let oldest = self.pages.iter().enumerate().max_by_key(|(_, page)| clock.wrapping_sub(page.used));
            oldest.ok_or(Error::NoMemory)?.0
        };
        self.save(index).await?;
        let len = (self.end - start).min(PAGE as u64) as usize;
        let page = &mut self.pages[index];
        page.start = None;
        let session = self.session.as_ref().ok_or(Error::Removed)?;
        session.read(start / self.block as u64, page.buffer.slice_mut(..len)).await?;
        page.start = Some(start);
        page.len = len;
        Ok(index)
    }

    async fn save(&mut self, index: usize) -> Result<()> {
        let page = &self.pages[index];
        let Some(start) = page.start.filter(|_| !page.dirty.is_empty()) else { return Ok(()) };
        let session = self.session()?;
        let block = self.block as u64;
        let from = start + (page.dirty.start - page.dirty.start % self.block) as u64;
        let to = start + page.dirty.end.next_multiple_of(self.block) as u64;
        let bytes = |from: u64, to: u64| page.buffer.slice((from - start) as usize..(to - start) as usize);
        session.write(from / block, bytes(from, to)).await?;
        if let Some(mirror) = &self.mirror {
            let (first, last) = (self.start + mirror.range.start, self.start + mirror.range.end);
            let (from, to) = (from.max(first), to.min(last));
            for copy in 1..=mirror.copies {
                if from < to {
                    session.write((from + copy * (last - first)) / block, bytes(from, to)).await?;
                }
            }
        }
        self.pages[index].dirty = 0..0;
        Ok(())
    }

    /// Writes all that changed to the medium.
    pub async fn flush(&mut self) -> Result<()> {
        for index in 0..self.pages.len() {
            self.save(index).await?;
        }
        Ok(())
    }

    /// Makes the medium have what the pages have of it, before it is used
    /// straight, and forgets the pages if it is to be written.
    async fn leave(&mut self, at: u64, len: usize, writes: bool) -> Result<()> {
        for index in 0..self.pages.len() {
            let page = &self.pages[index];
            if page.start.is_some_and(|start| start < at + len as u64 && at < start + page.len as u64) {
                self.save(index).await?;
                if writes {
                    self.pages[index].start = None;
                }
            }
        }
        Ok(())
    }

    /// Fills `out`, which is short, from pages.
    pub async fn copy(&mut self, mut offset: u64, mut out: &mut [u8]) -> Result<()> {
        while !out.is_empty() {
            let bytes = self.page(offset).await?;
            let len = bytes.len().min(out.len());
            let (part, rest) = out.split_at_mut(len);
            part.copy_from_slice(&bytes[..len]);
            offset += len as u64;
            out = rest;
        }
        Ok(())
    }

    /// Changes bytes in pages. If dropped, either all or nothing is changed.
    pub async fn update<const N: usize>(&mut self, offset: u64, change: impl FnOnce(&mut [u8; N])) -> Result<()> {
        const { assert!(N <= PAGE) };
        let mut bytes = [0; N];
        self.copy(offset, &mut bytes).await?;
        change(&mut bytes);
        // The pages that were used last are in memory still.
        let mut done = 0;
        while done < N {
            let part = self.cached_mut(offset + done as u64, N - done).ok_or(Error::NoMemory)?;
            part.copy_from_slice(&bytes[done..done + part.len()]);
            done += part.len();
        }
        Ok(())
    }

    /// How much of `len` bytes from `at` on to transfer straight: whole blocks,
    /// if there are at least as many as in a page.
    fn whole(&self, at: u64, len: usize) -> usize {
        let whole = if at.is_multiple_of(self.block as u64) { len - len % self.block } else { 0 };
        if whole >= PAGE { whole } else { 0 }
    }

    /// Fills `range` of `out`.
    pub async fn read(&mut self, mut offset: u64, out: &mut ReadBuffer<'_>, mut range: Range<usize>) -> Result<()> {
        while !range.is_empty() {
            let at = self.start.checked_add(offset).ok_or(Error::InvalidData)?;
            let whole = self.whole(at, range.len());
            let done = if whole > 0 { self.read_blocks(at, out, range.start..range.start + whole).await? } else { 0 };
            let done = if done > 0 {
                done
            } else {
                let bytes = self.page(offset).await?;
                let len = bytes.len().min(range.len());
                out[range.start..range.start + len].copy_from_slice(&bytes[..len]);
                len
            };
            offset += done as u64;
            range.start += done;
        }
        Ok(())
    }

    /// Returns how much it read, 0 if it has no memory for that.
    async fn read_blocks(&mut self, at: u64, out: &mut ReadBuffer<'_>, range: Range<usize>) -> Result<usize> {
        self.check(at, range.len())?;
        self.leave(at, range.len(), false).await?;
        let session = self.session()?;
        let lba = at / self.block as u64;
        if let ReadBuffer::Io(slice) = out
            && slice[range.start..].as_ptr().addr().is_multiple_of(IoBuffer::ALIGN)
        {
            session.read(lba, slice.slice_mut(range.clone())).await?;
            return Ok(range.len());
        }
        let len = range.len().min(BOUNCE);
        let Ok(mut buffer) = IoBuffer::new(len) else { return Ok(0) };
        session.read(lba, &mut buffer).await?;
        out[range.start..range.start + len].copy_from_slice(&buffer);
        Ok(len)
    }

    /// Writes `range` of `data`, or as many zeros.
    pub async fn write(&mut self, mut offset: u64, data: Option<&WriteBuffer<'_>>, mut range: Range<usize>) -> Result<()> {
        while !range.is_empty() {
            let at = self.start.checked_add(offset).ok_or(Error::InvalidData)?;
            // Up to where whole blocks start, if they do.
            let head = (at.next_multiple_of(self.block as u64) - at) as usize;
            let len = if head > 0 { range.len().min(head) } else { range.len() };
            let whole = self.whole(at, len);
            let done = if whole > 0 { self.write_blocks(at, data, range.start..range.start + whole).await? } else { 0 };
            let done = if done > 0 {
                done
            } else {
                self.page(offset).await?;
                let part = self.cached_mut(offset, len).ok_or(Error::NoMemory)?;
                match data {
                    Some(data) => part.copy_from_slice(&data[range.start..range.start + part.len()]),
                    None => part.fill(0),
                }
                part.len()
            };
            offset += done as u64;
            range.start += done;
        }
        Ok(())
    }

    /// Returns how much it wrote, 0 if it has no memory for that.
    async fn write_blocks(&mut self, at: u64, data: Option<&WriteBuffer<'_>>, range: Range<usize>) -> Result<usize> {
        self.check(at, range.len())?;
        self.leave(at, range.len(), true).await?;
        let session = self.session()?;
        let lba = at / self.block as u64;
        if let Some(WriteBuffer::Io(slice)) = data
            && slice[range.start..].as_ptr().addr().is_multiple_of(IoBuffer::ALIGN)
        {
            session.write(lba, slice.slice(range.clone())).await?;
            return Ok(range.len());
        }
        let len = range.len().min(BOUNCE);
        let Ok(mut buffer) = IoBuffer::new(len) else { return Ok(0) };
        if let Some(data) = data {
            buffer.copy_from_slice(&data[range.start..range.start + len]);
        }
        session.write(lba, IoSlice::from(&buffer)).await?;
        Ok(len)
    }

    fn check(&self, at: u64, len: usize) -> Result<()> {
        if at + len as u64 > self.end { Err(Error::InvalidData) } else { Ok(()) }
    }
}

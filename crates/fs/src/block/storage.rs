/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Bytes of a medium, by way of a few pages in memory or straight.
 */

use alloc::vec::Vec;
use core::ops::Range;

use devkit::IoBuffer;
use devkit::device::block::Session;

use crate::{Error, ReadBuffer, Result};

const PAGE: usize = 4096;
const PAGES: usize = 4;
/// The most to read at once for a buffer that the device cannot write.
const BOUNCE: usize = 32 * 1024;

struct Page {
    /// Of the medium. `None` while it is not read yet.
    start: Option<u64>,
    len: usize,
    used: u32,
    buffer: IoBuffer,
}

pub struct Storage {
    session: Option<Session>,
    /// Where the volume starts, which offsets are from.
    pub start: u64,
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
        Ok(Self { session: Some(session), start: 0, block: info.block_size, end, pages: Vec::new(), clock: 0 })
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

    fn touch(&mut self, index: usize, at: u64) -> &[u8] {
        self.clock = self.clock.wrapping_add(1);
        let page = &mut self.pages[index];
        page.used = self.clock;
        let from = (at - page.start.unwrap_or(at)) as usize;
        &page.buffer[from..page.len]
    }

    /// The bytes from `offset` to the end of their page, if that is in memory.
    pub fn cached(&mut self, offset: u64) -> Option<&[u8]> {
        let at = self.start.checked_add(offset)?;
        let index = self.find(at)?;
        Some(self.touch(index, at))
    }

    /// As `cached`, after reading the page if need be.
    pub async fn page(&mut self, offset: u64) -> Result<&[u8]> {
        self.session()?;
        let at = self.start.checked_add(offset).filter(|at| *at < self.end).ok_or(Error::InvalidData)?;
        let index = match self.find(at) {
            Some(index) => index,
            None => self.load(at - at % PAGE as u64).await?,
        };
        Ok(self.touch(index, at))
    }

    async fn load(&mut self, start: u64) -> Result<usize> {
        let index = if self.pages.len() < PAGES
            && let Ok(buffer) = IoBuffer::new(PAGE)
        {
            self.pages.push(Page { start: None, len: 0, used: 0, buffer });
            self.pages.len() - 1
        } else {
            let clock = self.clock;
            let oldest = self.pages.iter().enumerate().max_by_key(|(_, page)| clock.wrapping_sub(page.used));
            oldest.ok_or(Error::NoMemory)?.0
        };
        let len = (self.end - start).min(PAGE as u64) as usize;
        let page = &mut self.pages[index];
        page.start = None;
        let session = self.session.as_ref().ok_or(Error::Removed)?;
        session.read(start / self.block as u64, page.buffer.slice_mut(..len)).await?;
        page.start = Some(start);
        page.len = len;
        Ok(index)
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

    /// Fills `range` of `out`. Whole blocks go straight to it if there are at
    /// least as many as in a page.
    pub async fn read(&mut self, mut offset: u64, out: &mut ReadBuffer<'_>, mut range: Range<usize>) -> Result<()> {
        while !range.is_empty() {
            let at = self.start.checked_add(offset).ok_or(Error::InvalidData)?;
            let whole = if at.is_multiple_of(self.block as u64) { range.len() - range.len() % self.block } else { 0 };
            let done = if whole >= PAGE { self.read_blocks(at, out, range.start..range.start + whole).await? } else { 0 };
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
    async fn read_blocks(&self, at: u64, out: &mut ReadBuffer<'_>, range: Range<usize>) -> Result<usize> {
        let session = self.session()?;
        let lba = at / self.block as u64;
        if at + range.len() as u64 > self.end {
            return Err(Error::InvalidData);
        }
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
}

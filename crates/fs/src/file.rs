/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;

use devkit::IoSliceMut;
use devkit::executor::block_on;

use crate::mount::Resolved;
use crate::{Error, FileNode, Metadata, ReadBuffer, Result};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SeekFrom {
    Start(u64),
    End(i64),
    Current(i64),
}

/// A file open to read. Its calls return `Removed` for good once its medium is
/// removed or its file system unmounted.
pub struct File {
    node: Box<dyn FileNode>,
    position: u64,
}

impl File {
    pub fn open(path: &str) -> Result<Self> {
        block_on(Self::open_async(path))
    }

    pub async fn open_async(path: &str) -> Result<Self> {
        let at = Resolved::new(path)?;
        Ok(Self { node: at.filesystem().open(at.path()).await?, position: 0 })
    }

    /// Returns how much it read, which may be less than `buffer` takes, and is
    /// 0 at the end of the file.
    pub fn read(&mut self, buffer: &mut [u8]) -> Result<usize> {
        let read = self.read_at(buffer, self.position)?;
        self.position += read as u64;
        Ok(read)
    }

    /// May return without waiting.
    pub async fn read_async(&mut self, buffer: &mut [u8]) -> Result<usize> {
        let read = self.read_at_async(buffer, self.position).await?;
        self.position += read as u64;
        Ok(read)
    }

    /// `UnexpectedEof` if the file ends before `buffer` is full. After an
    /// error, how much was read is not known.
    pub fn read_exact(&mut self, mut buffer: &mut [u8]) -> Result<()> {
        while !buffer.is_empty() {
            let read = self.read(buffer)?;
            if read == 0 {
                return Err(Error::UnexpectedEof);
            }
            buffer = &mut buffer[read..];
        }
        Ok(())
    }

    pub async fn read_exact_async(&mut self, mut buffer: &mut [u8]) -> Result<()> {
        while !buffer.is_empty() {
            let read = self.read_async(buffer).await?;
            if read == 0 {
                return Err(Error::UnexpectedEof);
            }
            buffer = &mut buffer[read..];
        }
        Ok(())
    }

    /// As `read`, for an `IoBuffer`, which a device can write by itself. That
    /// is fastest for many whole blocks from a multiple of their size on.
    pub fn read_io<'a>(&mut self, buffer: impl Into<IoSliceMut<'a>>) -> Result<usize> {
        block_on(self.read_io_async(buffer))
    }

    pub async fn read_io_async(&mut self, buffer: impl Into<IoSliceMut<'_>>) -> Result<usize> {
        let read = self.node.read_at(self.position, ReadBuffer::Io(buffer.into())).await?;
        self.position += read as u64;
        Ok(read)
    }

    /// As `read`, from `offset`, without moving the position.
    pub fn read_at(&self, buffer: &mut [u8], offset: u64) -> Result<usize> {
        match self.node.try_read_at(offset, buffer) {
            Some(result) => result,
            None => block_on(self.node.read_at(offset, ReadBuffer::Bytes(buffer))),
        }
    }

    pub async fn read_at_async(&self, buffer: &mut [u8], offset: u64) -> Result<usize> {
        match self.node.try_read_at(offset, buffer) {
            Some(result) => result,
            None => self.node.read_at(offset, ReadBuffer::Bytes(buffer)).await,
        }
    }

    /// Returns the new position, which may be past the end of the file.
    pub fn seek(&mut self, to: SeekFrom) -> Result<u64> {
        let len = if matches!(to, SeekFrom::End(_)) { self.metadata()?.len() } else { 0 };
        self.move_to(to, len)
    }

    pub async fn seek_async(&mut self, to: SeekFrom) -> Result<u64> {
        let len = if matches!(to, SeekFrom::End(_)) { self.metadata_async().await?.len() } else { 0 };
        self.move_to(to, len)
    }

    fn move_to(&mut self, to: SeekFrom, len: u64) -> Result<u64> {
        let position = match to {
            SeekFrom::Start(position) => Some(position),
            SeekFrom::End(offset) => len.checked_add_signed(offset),
            SeekFrom::Current(offset) => self.position.checked_add_signed(offset),
        };
        self.position = position.ok_or(Error::InvalidInput)?;
        Ok(self.position)
    }

    pub fn metadata(&self) -> Result<Metadata> {
        block_on(self.metadata_async())
    }

    pub async fn metadata_async(&self) -> Result<Metadata> {
        self.node.metadata().await
    }
}

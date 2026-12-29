/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;

use devkit::executor::block_on;
use devkit::{IoSlice, IoSliceMut};

use crate::mount::Resolved;
use crate::{Error, FileNode, Metadata, OpenOptions, ReadBuffer, Result, WriteBuffer};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SeekFrom {
    Start(u64),
    End(i64),
    Current(i64),
}

/// An open file. Its calls return `Removed` for good once its medium is
/// removed or its file system unmounted. What was written may be saved after
/// it is dropped, when errors are only logged: `sync_all` returns them.
pub struct File {
    node: Box<dyn FileNode>,
    position: u64,
    can_read: bool,
    can_write: bool,
    appends: bool,
}

impl File {
    /// To read.
    pub fn open(path: &str) -> Result<Self> {
        block_on(Self::open_async(path))
    }

    pub async fn open_async(path: &str) -> Result<Self> {
        OpenOptions::new().read(true).open_async(path).await
    }

    /// To write, empty, whether there was such a file or not.
    pub fn create(path: &str) -> Result<Self> {
        block_on(Self::create_async(path))
    }

    pub async fn create_async(path: &str) -> Result<Self> {
        OpenOptions::new().write(true).create(true).truncate(true).open_async(path).await
    }

    pub(crate) async fn open_with(path: &str, options: &OpenOptions) -> Result<Self> {
        let at = Resolved::new(path)?;
        let node = at.filesystem().open(at.path(), options).await?;
        let (can_read, can_write) = (options.is_read(), options.is_write());
        Ok(Self { node, position: 0, can_read, can_write, appends: options.is_append() })
    }

    fn check(&self, is_allowed: bool) -> Result<()> {
        if is_allowed { Ok(()) } else { Err(Error::PermissionDenied) }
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
        self.check(self.can_read)?;
        let read = self.node.read_at(self.position, ReadBuffer::Io(buffer.into())).await?;
        self.position += read as u64;
        Ok(read)
    }

    /// As `read`, from `offset`, without moving the position.
    pub fn read_at(&self, buffer: &mut [u8], offset: u64) -> Result<usize> {
        self.check(self.can_read)?;
        match self.node.try_read_at(offset, buffer) {
            Some(result) => result,
            None => block_on(self.node.read_at(offset, ReadBuffer::Bytes(buffer))),
        }
    }

    pub async fn read_at_async(&self, buffer: &mut [u8], offset: u64) -> Result<usize> {
        self.check(self.can_read)?;
        match self.node.try_read_at(offset, buffer) {
            Some(result) => result,
            None => self.node.read_at(offset, ReadBuffer::Bytes(buffer)).await,
        }
    }

    /// Writes all of `data`, and returns its length. After an error, some of
    /// it may be written.
    pub fn write(&mut self, data: &[u8]) -> Result<usize> {
        self.write_all(data)?;
        Ok(data.len())
    }

    pub async fn write_async(&mut self, data: &[u8]) -> Result<usize> {
        self.write_all_async(data).await?;
        Ok(data.len())
    }

    pub fn write_all(&mut self, data: &[u8]) -> Result<()> {
        self.position = self.put(data, self.position)?;
        Ok(())
    }

    /// May return without waiting.
    pub async fn write_all_async(&mut self, data: &[u8]) -> Result<()> {
        self.position = self.put_async(data, self.position).await?;
        Ok(())
    }

    /// As `write_all`, for an `IoBuffer`, which a device can read by itself.
    /// That is fastest for many whole blocks from a multiple of their size on.
    pub fn write_io<'a>(&mut self, data: impl Into<IoSlice<'a>>) -> Result<()> {
        block_on(self.write_io_async(data))
    }

    pub async fn write_io_async(&mut self, data: impl Into<IoSlice<'_>>) -> Result<()> {
        self.check(self.can_write)?;
        self.position = self.node.write_at(self.target(self.position), WriteBuffer::Io(data.into())).await?;
        Ok(())
    }

    /// As `write`, at `offset`, without moving the position. If the file was
    /// opened to append, it goes to the end all the same.
    pub fn write_at(&self, data: &[u8], offset: u64) -> Result<usize> {
        self.put(data, offset)?;
        Ok(data.len())
    }

    pub async fn write_at_async(&self, data: &[u8], offset: u64) -> Result<usize> {
        self.put_async(data, offset).await?;
        Ok(data.len())
    }

    fn target(&self, offset: u64) -> Option<u64> {
        if self.appends { None } else { Some(offset) }
    }

    fn put(&self, data: &[u8], offset: u64) -> Result<u64> {
        self.check(self.can_write)?;
        let offset = self.target(offset);
        match self.node.try_write_at(offset, data) {
            Some(result) => result,
            None => block_on(self.node.write_at(offset, WriteBuffer::Bytes(data))),
        }
    }

    async fn put_async(&self, data: &[u8], offset: u64) -> Result<u64> {
        self.check(self.can_write)?;
        let offset = self.target(offset);
        match self.node.try_write_at(offset, data) {
            Some(result) => result,
            None => self.node.write_at(offset, WriteBuffer::Bytes(data)).await,
        }
    }

    /// Cuts the file off, or adds zeros. The position stays.
    pub fn set_len(&self, len: u64) -> Result<()> {
        block_on(self.set_len_async(len))
    }

    pub async fn set_len_async(&self, len: u64) -> Result<()> {
        self.check(self.can_write)?;
        self.node.set_len(len).await
    }

    /// Returns once all that was written to the file stays without power.
    pub fn sync_all(&self) -> Result<()> {
        block_on(self.sync_all_async())
    }

    pub async fn sync_all_async(&self) -> Result<()> {
        self.node.sync().await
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

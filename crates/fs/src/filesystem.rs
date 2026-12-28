/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What a file system implements to be mounted.
 */

use alloc::boxed::Box;
use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::pin::Pin;

use devkit::IoSliceMut;

use crate::{DirEntry, Metadata, Result};

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Paths are relative to the root of the file system: names joined by `/`,
/// none of them empty, `.` or `..`. The root is the empty path.
pub trait FileSystem: Send + Sync + 'static {
    fn open<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<Box<dyn FileNode>>>;

    fn read_dir<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<Box<dyn Directory>>>;

    fn metadata<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<Metadata>>;

    /// Lets go of what the file system is on. From then on all calls, also of
    /// files and directories that are open, return `Removed`.
    fn unmount(&self) -> BoxFuture<'_, Result<()>>;
}

/// A file that is open. Where to read is up to the caller.
pub trait FileNode: Send + Sync {
    /// Reads what can be read without waiting. `None` if that is nothing, and
    /// always if the file system does not know.
    fn try_read_at(&self, offset: u64, buffer: &mut [u8]) -> Option<Result<usize>> {
        let _ = (offset, buffer);
        None
    }

    /// Returns how much it read, which may be less than `buffer` takes, but is
    /// 0 only at the end of the file or if `buffer` is empty.
    fn read_at<'a>(&'a self, offset: u64, buffer: ReadBuffer<'a>) -> BoxFuture<'a, Result<usize>>;

    fn metadata(&self) -> BoxFuture<'_, Result<Metadata>>;
}

/// A directory that is read, in any order.
pub trait Directory: Send {
    /// `None` after the last entry. `.` and `..` are no entries.
    fn next(&mut self) -> BoxFuture<'_, Result<Option<DirEntry>>>;
}

/// Where to put what is read. A device can write to `Io` by itself.
pub enum ReadBuffer<'a> {
    Bytes(&'a mut [u8]),
    Io(IoSliceMut<'a>),
}

impl Deref for ReadBuffer<'_> {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match self {
            Self::Bytes(bytes) => bytes,
            Self::Io(slice) => slice,
        }
    }
}

impl DerefMut for ReadBuffer<'_> {
    fn deref_mut(&mut self) -> &mut [u8] {
        match self {
            Self::Bytes(bytes) => bytes,
            Self::Io(slice) => slice,
        }
    }
}

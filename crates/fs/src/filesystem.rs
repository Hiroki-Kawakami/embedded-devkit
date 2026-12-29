/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What a file system implements to be mounted. The defaults are of one that
 * cannot be changed.
 */

use alloc::boxed::Box;
use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::pin::Pin;

use devkit::{IoSlice, IoSliceMut};

use crate::{DirEntry, Error, Metadata, OpenOptions, Result};

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

fn unsupported<'a, T: Send + 'a>() -> BoxFuture<'a, Result<T>> {
    Box::pin(async { Err(Error::Unsupported) })
}

/// Paths are relative to the root of the file system: names joined by `/`,
/// none of them empty, `.` or `..`. The root is the empty path.
pub trait FileSystem: Send + Sync + 'static {
    /// `options` do not contradict each other. Whether the file may be read or
    /// written is checked by the caller, where to append by the `FileNode`.
    fn open<'a>(&'a self, path: &'a str, options: &'a OpenOptions) -> BoxFuture<'a, Result<Box<dyn FileNode>>>;

    fn read_dir<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<Box<dyn Directory>>>;

    fn metadata<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<Metadata>>;

    fn create_dir<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<()>> {
        let _ = path;
        unsupported()
    }

    fn remove_file<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<()>> {
        let _ = path;
        unsupported()
    }

    fn remove_dir<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<()>> {
        let _ = path;
        unsupported()
    }

    fn rename<'a>(&'a self, from: &'a str, to: &'a str) -> BoxFuture<'a, Result<()>> {
        let _ = (from, to);
        unsupported()
    }

    /// Saves all changes, and lets go of what the file system is on, also if
    /// that fails. From then on all calls, also of files and directories that
    /// are open, return `Removed`.
    fn unmount(&self) -> BoxFuture<'_, Result<()>>;
}

impl FileSystem for Box<dyn FileSystem> {
    fn open<'a>(&'a self, path: &'a str, options: &'a OpenOptions) -> BoxFuture<'a, Result<Box<dyn FileNode>>> {
        (**self).open(path, options)
    }

    fn read_dir<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<Box<dyn Directory>>> {
        (**self).read_dir(path)
    }

    fn metadata<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<Metadata>> {
        (**self).metadata(path)
    }

    fn create_dir<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<()>> {
        (**self).create_dir(path)
    }

    fn remove_file<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<()>> {
        (**self).remove_file(path)
    }

    fn remove_dir<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<()>> {
        (**self).remove_dir(path)
    }

    fn rename<'a>(&'a self, from: &'a str, to: &'a str) -> BoxFuture<'a, Result<()>> {
        (**self).rename(from, to)
    }

    fn unmount(&self) -> BoxFuture<'_, Result<()>> {
        (**self).unmount()
    }
}

/// A file that is open. Where to read and write is up to the caller.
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

    /// As `write_at`, if it can be done without waiting. `None` if not, and
    /// nothing is written.
    fn try_write_at(&self, offset: Option<u64>, data: &[u8]) -> Option<Result<u64>> {
        let _ = (offset, data);
        None
    }

    /// Writes all of `data` at `offset`, or at the end of the file for `None`,
    /// and returns the offset after it. What is between the end of the file
    /// and `offset` becomes zeros.
    fn write_at<'a>(&'a self, offset: Option<u64>, data: WriteBuffer<'a>) -> BoxFuture<'a, Result<u64>> {
        let _ = (offset, data);
        unsupported()
    }

    /// Cuts the file off, or adds zeros.
    fn set_len(&self, len: u64) -> BoxFuture<'_, Result<()>> {
        let _ = len;
        unsupported()
    }

    /// Returns once all that was written stays without power.
    fn sync(&self) -> BoxFuture<'_, Result<()>> {
        Box::pin(async { Ok(()) })
    }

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

/// What to write. A device can read `Io` by itself.
pub enum WriteBuffer<'a> {
    Bytes(&'a [u8]),
    Io(IoSlice<'a>),
}

impl Deref for WriteBuffer<'_> {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match self {
            Self::Bytes(bytes) => bytes,
            Self::Io(slice) => slice,
        }
    }
}

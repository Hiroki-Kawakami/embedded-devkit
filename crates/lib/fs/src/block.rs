/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The file systems of block devices.
 */

mod cluster;
mod directory;
mod exfat;
mod fat;
mod partition;
mod space;
mod storage;
mod volume;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use devkit::device::block::Session;
use devkit::executor::block_on;
use devkit::sync::Mutex;

use crate::{
    BoxFuture, DirEntry, Directory, Error, FileNode, FileSystem, Metadata, OpenOptions, ReadBuffer, Result, WriteBuffer,
};
use directory::{Entries, decode};
use storage::Storage;
use volume::{Shared, State};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Format {
    Fat12,
    Fat16,
    Fat32,
    ExFat,
}

/// What is on a medium, by a crate that adds it to those that `open` knows.
pub trait MediaFormat: Send + Sync {
    /// Whether the medium is of this format.
    fn is_on<'a>(&'a self, session: &'a Session) -> BoxFuture<'a, Result<bool>>;

    /// Only called if `is_on` was true.
    fn open(&self, session: Session) -> BoxFuture<'_, Result<Box<dyn FileSystem>>>;
}

static ADDED: Mutex<Vec<&'static dyn MediaFormat>> = Mutex::new(Vec::new());

/// Has `open` look for `format` from now on, before FAT and exFAT.
pub fn add_format(format: &'static dyn MediaFormat) {
    ADDED.lock().push(format);
}

/// Opens what is on the medium: of a format that was added, or else a `Volume`.
/// `Unformatted` if it is neither.
pub fn open(session: Session) -> Result<Box<dyn FileSystem>> {
    block_on(open_async(session))
}

pub async fn open_async(session: Session) -> Result<Box<dyn FileSystem>> {
    let added = ADDED.lock().clone();
    for format in added {
        if format.is_on(&session).await? {
            return format.open(session).await;
        }
    }
    Ok(Box::new(Volume::open_async(session).await?))
}

/// FAT or exFAT on a block device, which it has open until it is unmounted or
/// dropped, with all that is open on it.
pub struct Volume(Arc<Shared>);

impl Volume {
    /// Finds the first one, in a partition or all of the medium. `Unformatted`
    /// if there is none.
    pub fn open(session: Session) -> Result<Self> {
        block_on(Self::open_async(session))
    }

    pub async fn open_async(session: Session) -> Result<Self> {
        let mut storage = Storage::new(session)?;
        for start in partition::starts(&mut storage).await? {
            storage.start = start;
            if storage.len() < 512 {
                continue;
            }
            let mut boot = [0; 512];
            storage.copy(0, &mut boot).await?;
            if let Some((geometry, root)) = exfat::parse(&boot, &storage).or_else(|| fat::parse(&boot, &mut storage)) {
                return Ok(Self(Arc::new(Shared { state: Mutex::new(State::new(storage)), geometry, root })));
            }
        }
        Err(Error::Unformatted)
    }

    pub fn format(&self) -> Format {
        self.0.geometry.format
    }
}

impl FileSystem for Volume {
    fn open<'a>(&'a self, path: &'a str, options: &'a OpenOptions) -> BoxFuture<'a, Result<Box<dyn FileNode>>> {
        Box::pin(async move {
            let token = self.0.state.lock_async().await.open(&self.0, path, options).await?;
            Ok(Box::new(Node { volume: self.0.clone(), token }) as Box<dyn FileNode>)
        })
    }

    fn read_dir<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<Box<dyn Directory>>> {
        Box::pin(async move {
            let (token, entries) = self.0.state.lock_async().await.open_dir(&self.0, path).await?;
            Ok(Box::new(List { volume: self.0.clone(), _token: token, entries }) as Box<dyn Directory>)
        })
    }

    fn metadata<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<Metadata>> {
        Box::pin(async move { self.0.state.lock_async().await.metadata(&self.0, path).await })
    }

    fn create_dir<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { self.0.state.lock_async().await.create_dir(&self.0, path).await })
    }

    fn remove_file<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { self.0.state.lock_async().await.remove(&self.0, path, false).await })
    }

    fn remove_dir<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { self.0.state.lock_async().await.remove(&self.0, path, true).await })
    }

    fn rename<'a>(&'a self, from: &'a str, to: &'a str) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { self.0.state.lock_async().await.rename(&self.0, from, to).await })
    }

    fn unmount(&self) -> BoxFuture<'_, Result<()>> {
        Box::pin(async move {
            let mut state = self.0.state.lock_async().await;
            let result = state.idle(&self.0).await;
            state.close();
            result
        })
    }
}

struct List {
    volume: Arc<Shared>,
    _token: Arc<()>,
    entries: Entries,
}

impl Directory for List {
    fn next(&mut self) -> BoxFuture<'_, Result<Option<DirEntry>>> {
        Box::pin(async move {
            let mut state = self.volume.state.lock_async().await;
            state.begin_read(&self.volume).await?;
            let next = self.entries.next(&self.volume.geometry, &mut state.storage).await?;
            let Some(mut item) = next else { return Ok(None) };
            item.places = core::mem::take(&mut self.entries.places);
            let name: String = decode(&self.entries.name).collect();
            Ok(Some(DirEntry::new(name, state.metadata_of(&self.volume, &item))))
        })
    }
}

struct Node {
    volume: Arc<Shared>,
    token: Arc<()>,
}

impl FileNode for Node {
    fn try_read_at(&self, offset: u64, buffer: &mut [u8]) -> Option<Result<usize>> {
        self.volume.state.try_lock()?.try_read(&self.volume, &self.token, offset, buffer)
    }

    fn read_at<'a>(&'a self, offset: u64, buffer: ReadBuffer<'a>) -> BoxFuture<'a, Result<usize>> {
        Box::pin(async move {
            self.volume.state.lock_async().await.read(&self.volume, &self.token, offset, buffer).await
        })
    }

    fn try_write_at(&self, offset: Option<u64>, data: &[u8]) -> Option<Result<u64>> {
        self.volume.state.try_lock()?.try_write(&self.volume, &self.token, offset, data)
    }

    fn write_at<'a>(&'a self, offset: Option<u64>, data: WriteBuffer<'a>) -> BoxFuture<'a, Result<u64>> {
        Box::pin(async move {
            self.volume.state.lock_async().await.write(&self.volume, &self.token, offset, data).await
        })
    }

    fn set_len(&self, len: u64) -> BoxFuture<'_, Result<()>> {
        Box::pin(async move { self.volume.state.lock_async().await.set_len(&self.volume, &self.token, len).await })
    }

    fn sync(&self) -> BoxFuture<'_, Result<()>> {
        Box::pin(async move { self.volume.state.lock_async().await.sync(&self.volume, &self.token).await })
    }

    fn metadata(&self) -> BoxFuture<'_, Result<Metadata>> {
        Box::pin(async move { self.volume.state.lock_async().await.metadata_at(&self.token) })
    }
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from(u16_at(bytes, at)) | u32::from(u16_at(bytes, at + 2)) << 16
}

fn u64_at(bytes: &[u8], at: usize) -> u64 {
    u64::from(u32_at(bytes, at)) | u64::from(u32_at(bytes, at + 4)) << 32
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The file systems of block devices, to read.
 */

mod cluster;
mod exfat;
mod fat;
mod partition;
mod storage;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::char::{REPLACEMENT_CHARACTER, decode_utf16};

use devkit::device::block::Session;
use devkit::executor::block_on;
use devkit::sync::Mutex;
use devkit::time::SystemTime;

use crate::{BoxFuture, DirEntry, Directory, Error, FileNode, FileSystem, FileType, Metadata, ReadBuffer, Result};
use cluster::{Geometry, Stream};
use storage::Storage;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Format {
    Fat12,
    Fat16,
    Fat32,
    ExFat,
}

/// Finds the first volume of a known format, in a partition or all of the
/// medium. `Unformatted` if there is none.
pub fn open(session: Session) -> Result<Volume> {
    block_on(open_async(session))
}

pub async fn open_async(session: Session) -> Result<Volume> {
    let mut storage = Storage::new(session)?;
    for start in partition::starts(&mut storage).await? {
        storage.start = start;
        if storage.len() < 512 {
            continue;
        }
        let mut boot = [0; 512];
        storage.copy(0, &mut boot).await?;
        if let Some((geometry, root)) = exfat::parse(&boot, &storage).or_else(|| fat::parse(&boot, &storage)) {
            return Ok(Volume(Arc::new(Shared { storage: Mutex::new(storage), geometry, root })));
        }
    }
    Err(Error::Unformatted)
}

/// A file system on a block device, which it has open until it is unmounted
/// or dropped, with all that is open on it.
pub struct Volume(Arc<Shared>);

impl Volume {
    pub fn format(&self) -> Format {
        self.0.geometry.format
    }
}

struct Shared {
    storage: Mutex<Storage>,
    geometry: Geometry,
    root: Stream,
}

/// What a directory tells of a file or a directory.
struct Item {
    is_dir: bool,
    len: u64,
    /// The bytes from here to `len` are 0, whatever the medium has.
    valid: u64,
    stream: Stream,
    modified: Option<SystemTime>,
}

impl Item {
    fn metadata(&self) -> Metadata {
        Metadata::new(if self.is_dir { FileType::Directory } else { FileType::File }, self.len, self.modified)
    }
}

/// Reads the entries of a directory. After `next`, the names are those of the
/// item that it returned, in UTF-16.
struct Entries {
    stream: Stream,
    position: u64,
    name: Vec<u16>,
    /// The other name, if there is one.
    short: Vec<u16>,
}

impl Entries {
    fn new(stream: Stream) -> Self {
        Self { stream, position: 0, name: Vec::new(), short: Vec::new() }
    }

    /// `false` at the end of the directory.
    async fn read(&mut self, geometry: &Geometry, storage: &mut Storage, entry: &mut [u8; 32]) -> Result<bool> {
        let Some((offset, _)) = self.stream.locate(geometry, storage, self.position, 32).await? else {
            return Ok(false);
        };
        storage.copy(offset, entry).await?;
        Ok(true)
    }

    async fn next(&mut self, geometry: &Geometry, storage: &mut Storage) -> Result<Option<Item>> {
        match geometry.format {
            Format::ExFat => exfat::next(self, geometry, storage).await,
            _ => fat::next(self, geometry, storage).await,
        }
    }

    fn is_named(&self, name: &str) -> bool {
        let is = |units: &[u16]| decode(units).map(fold).eq(name.chars().map(fold));
        is(&self.name) || !self.short.is_empty() && is(&self.short)
    }
}

fn decode(units: &[u16]) -> impl Iterator<Item = char> {
    decode_utf16(units.iter().copied()).map(|c| c.unwrap_or(REPLACEMENT_CHARACTER))
}

/// The same for the upper and the lower case of a letter.
fn fold(c: char) -> char {
    let mut upper = c.to_uppercase();
    match (upper.next(), upper.next()) {
        (Some(upper), None) => upper,
        _ => c,
    }
}

impl Shared {
    async fn find(&self, storage: &mut Storage, path: &str) -> Result<Item> {
        let mut item = Item { is_dir: true, len: 0, valid: 0, stream: self.root.clone(), modified: None };
        for name in path.split('/').filter(|name| !name.is_empty()) {
            if !item.is_dir {
                return Err(Error::NotADirectory);
            }
            let mut entries = Entries::new(item.stream);
            item = loop {
                let next = entries.next(&self.geometry, storage).await?.ok_or(Error::NotFound)?;
                if entries.is_named(name) {
                    break next;
                }
            };
        }
        Ok(item)
    }
}

impl FileSystem for Volume {
    fn open<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<Box<dyn FileNode>>> {
        Box::pin(async move {
            let mut storage = self.0.storage.lock_async().await;
            storage.session()?;
            let item = self.0.find(&mut storage, path).await?;
            if item.is_dir {
                return Err(Error::IsADirectory);
            }
            let (metadata, valid) = (item.metadata(), item.valid);
            let node = Node { volume: self.0.clone(), stream: Mutex::new(item.stream), metadata, valid };
            Ok(Box::new(node) as Box<dyn FileNode>)
        })
    }

    fn read_dir<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<Box<dyn Directory>>> {
        Box::pin(async move {
            let mut storage = self.0.storage.lock_async().await;
            storage.session()?;
            let item = self.0.find(&mut storage, path).await?;
            if !item.is_dir {
                return Err(Error::NotADirectory);
            }
            let list = List { volume: self.0.clone(), entries: Entries::new(item.stream) };
            Ok(Box::new(list) as Box<dyn Directory>)
        })
    }

    fn metadata<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<Metadata>> {
        Box::pin(async move {
            let mut storage = self.0.storage.lock_async().await;
            storage.session()?;
            Ok(self.0.find(&mut storage, path).await?.metadata())
        })
    }

    fn unmount(&self) -> BoxFuture<'_, Result<()>> {
        Box::pin(async move {
            self.0.storage.lock_async().await.close();
            Ok(())
        })
    }
}

struct List {
    volume: Arc<Shared>,
    entries: Entries,
}

impl Directory for List {
    fn next(&mut self) -> BoxFuture<'_, Result<Option<DirEntry>>> {
        Box::pin(async move {
            let mut storage = self.volume.storage.lock_async().await;
            storage.session()?;
            let Some(item) = self.entries.next(&self.volume.geometry, &mut storage).await? else { return Ok(None) };
            let name: String = decode(&self.entries.name).collect();
            Ok(Some(DirEntry::new(name, item.metadata())))
        })
    }
}

struct Node {
    volume: Arc<Shared>,
    /// Locked after the storage.
    stream: Mutex<Stream>,
    metadata: Metadata,
    valid: u64,
}

impl FileNode for Node {
    fn try_read_at(&self, offset: u64, buffer: &mut [u8]) -> Option<Result<usize>> {
        let mut storage = self.volume.storage.try_lock()?;
        if let Err(error) = storage.session() {
            return Some(Err(error));
        }
        let left = self.metadata.len().saturating_sub(offset).min(buffer.len() as u64);
        if left == 0 {
            return Some(Ok(0));
        }
        let valid = self.valid.saturating_sub(offset).min(left);
        if valid == 0 {
            buffer[..left as usize].fill(0);
            return Some(Ok(left as usize));
        }
        let (at, len) = self.stream.try_lock()?.known(&self.volume.geometry, offset)?;
        let bytes = storage.cached(at)?;
        let read = (bytes.len() as u64).min(len).min(valid) as usize;
        buffer[..read].copy_from_slice(&bytes[..read]);
        Some(Ok(read))
    }

    fn read_at<'a>(&'a self, offset: u64, mut buffer: ReadBuffer<'a>) -> BoxFuture<'a, Result<usize>> {
        Box::pin(async move {
            let mut storage = self.volume.storage.lock_async().await;
            storage.session()?;
            let mut stream = self.stream.lock_async().await;
            let total = self.metadata.len().saturating_sub(offset).min(buffer.len() as u64) as usize;
            let valid = self.valid.saturating_sub(offset).min(total as u64) as usize;
            let mut read = 0;
            while read < valid {
                let want = (valid - read) as u64;
                let place = stream.locate(&self.volume.geometry, &mut storage, offset + read as u64, want).await?;
                let Some((at, len)) = place else {
                    devkit::error!("the chain of a file of {} bytes is too short", self.metadata.len());
                    return Err(Error::InvalidData);
                };
                let end = read + len.min(want) as usize;
                storage.read(at, &mut buffer, read..end).await?;
                read = end;
            }
            buffer[valid..total].fill(0);
            Ok(total)
        })
    }

    fn metadata(&self) -> BoxFuture<'_, Result<Metadata>> {
        Box::pin(async move {
            self.volume.storage.lock_async().await.session()?;
            Ok(self.metadata.clone())
        })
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

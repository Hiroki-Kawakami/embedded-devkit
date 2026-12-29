/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::string::String;

use devkit::executor::block_on;
use devkit::time::SystemTime;

use crate::mount::Resolved;
use crate::{Directory, Error, Result};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FileType {
    File,
    Directory,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Metadata {
    file_type: FileType,
    len: u64,
    modified: Option<SystemTime>,
}

impl Metadata {
    pub const fn new(file_type: FileType, len: u64, modified: Option<SystemTime>) -> Self {
        Self { file_type, len, modified }
    }

    pub fn file_type(&self) -> FileType {
        self.file_type
    }

    pub fn is_dir(&self) -> bool {
        self.file_type == FileType::Directory
    }

    pub fn is_file(&self) -> bool {
        self.file_type == FileType::File
    }

    /// In bytes, 0 for a directory.
    #[expect(clippy::len_without_is_empty)]
    pub fn len(&self) -> u64 {
        self.len
    }

    /// `None` if the file system does not know.
    pub fn modified(&self) -> Option<SystemTime> {
        self.modified
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DirEntry {
    name: String,
    metadata: Metadata,
}

impl DirEntry {
    pub fn new(name: String, metadata: Metadata) -> Self {
        Self { name, metadata }
    }

    pub fn file_name(&self) -> &str {
        &self.name
    }

    pub fn file_type(&self) -> FileType {
        self.metadata.file_type
    }

    pub fn metadata(&self) -> &Metadata {
        &self.metadata
    }
}

/// The entries of a directory. As an iterator, it blocks.
pub struct ReadDir {
    directory: Box<dyn Directory>,
}

impl ReadDir {
    pub async fn next_async(&mut self) -> Option<Result<DirEntry>> {
        self.directory.next().await.transpose()
    }
}

impl Iterator for ReadDir {
    type Item = Result<DirEntry>;

    fn next(&mut self) -> Option<Self::Item> {
        block_on(self.next_async())
    }
}

pub fn read_dir(path: &str) -> Result<ReadDir> {
    block_on(read_dir_async(path))
}

pub async fn read_dir_async(path: &str) -> Result<ReadDir> {
    let at = Resolved::new(path)?;
    Ok(ReadDir { directory: at.filesystem().read_dir(at.path()).await? })
}

pub fn create_dir(path: &str) -> Result<()> {
    block_on(create_dir_async(path))
}

pub async fn create_dir_async(path: &str) -> Result<()> {
    let at = Resolved::new(path)?;
    at.filesystem().create_dir(at.path()).await
}

/// Also creates the directories that `path` is in. That they are there already
/// is no error.
pub fn create_dir_all(path: &str) -> Result<()> {
    block_on(create_dir_all_async(path))
}

pub async fn create_dir_all_async(path: &str) -> Result<()> {
    let at = Resolved::new(path)?;
    let path = at.path();
    for end in path.match_indices('/').map(|(end, _)| end).chain([path.len()]) {
        match at.filesystem().create_dir(&path[..end]).await {
            Err(Error::AlreadyExists) if at.filesystem().metadata(&path[..end]).await?.is_dir() => {}
            Err(Error::AlreadyExists) if end < path.len() => return Err(Error::NotADirectory),
            result => result?,
        }
    }
    Ok(())
}

/// `InUse` while the file is open.
pub fn remove_file(path: &str) -> Result<()> {
    block_on(remove_file_async(path))
}

pub async fn remove_file_async(path: &str) -> Result<()> {
    let at = Resolved::new(path)?;
    at.filesystem().remove_file(at.path()).await
}

/// `DirectoryNotEmpty` if there is anything in it, `InUse` while a `ReadDir`
/// of it is there.
pub fn remove_dir(path: &str) -> Result<()> {
    block_on(remove_dir_async(path))
}

pub async fn remove_dir_async(path: &str) -> Result<()> {
    let at = Resolved::new(path)?;
    at.filesystem().remove_dir(at.path()).await
}

/// Moves a file or directory, which may be open, on its file system. If there
/// is a file `to`, or an empty directory for a directory, it is replaced, but
/// `InUse` if that is open.
pub fn rename(from: &str, to: &str) -> Result<()> {
    block_on(rename_async(from, to))
}

pub async fn rename_async(from: &str, to: &str) -> Result<()> {
    let (from, to) = (Resolved::new(from)?, Resolved::new(to)?);
    if !from.is_with(&to) {
        return Err(Error::CrossesDevices);
    }
    from.filesystem().rename(from.path(), to.path()).await
}

pub fn metadata(path: &str) -> Result<Metadata> {
    block_on(metadata_async(path))
}

pub async fn metadata_async(path: &str) -> Result<Metadata> {
    let at = Resolved::new(path)?;
    at.filesystem().metadata(at.path()).await
}

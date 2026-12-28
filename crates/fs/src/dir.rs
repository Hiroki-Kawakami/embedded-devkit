/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::string::String;

use devkit::executor::block_on;
use devkit::time::SystemTime;

use crate::mount::Resolved;
use crate::{Directory, Result};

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

pub fn metadata(path: &str) -> Result<Metadata> {
    block_on(metadata_async(path))
}

pub async fn metadata_async(path: &str) -> Result<Metadata> {
    let at = Resolved::new(path)?;
    at.filesystem().metadata(at.path()).await
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Files by their paths, on file systems of any kind that are mounted, and the
 * file systems of block devices.
 */

#![cfg_attr(not(test), no_std)]

extern crate alloc;

pub mod block;
mod dir;
mod error;
mod file;
mod filesystem;
mod mount;
mod options;
mod path;
#[cfg(test)]
mod tests;
mod thread;

pub use dir::{
    DirEntry, FileType, Metadata, ReadDir, create_dir, create_dir_all, create_dir_all_async, create_dir_async, metadata,
    metadata_async, read_dir, read_dir_async, remove_dir, remove_dir_async, remove_file, remove_file_async, rename,
    rename_async,
};
pub use error::{Error, Result};
pub use file::{File, SeekFrom};
pub use filesystem::{BoxFuture, Directory, FileNode, FileSystem, ReadBuffer, WriteBuffer};
pub use mount::{Mount, mount, mounts};
pub use options::OpenOptions;

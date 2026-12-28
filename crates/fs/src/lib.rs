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
mod path;
#[cfg(test)]
mod tests;

pub use dir::{DirEntry, FileType, Metadata, ReadDir, metadata, metadata_async, read_dir, read_dir_async};
pub use error::{Error, Result};
pub use file::{File, SeekFrom};
pub use filesystem::{BoxFuture, Directory, FileNode, FileSystem, ReadBuffer};
pub use mount::{Mount, mount, mounts};

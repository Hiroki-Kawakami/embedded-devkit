/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use devkit::executor::block_on;

use crate::{Error, File, Result};

/// How to open a file, as `std::fs::OpenOptions`.
#[derive(Clone, Default, Debug)]
pub struct OpenOptions {
    read: bool,
    write: bool,
    append: bool,
    truncate: bool,
    create: bool,
    create_new: bool,
}

impl OpenOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn read(&mut self, read: bool) -> &mut Self {
        self.read = read;
        self
    }

    pub fn write(&mut self, write: bool) -> &mut Self {
        self.write = write;
        self
    }

    /// To write only at what is the end of the file then.
    pub fn append(&mut self, append: bool) -> &mut Self {
        self.append = append;
        self
    }

    pub fn truncate(&mut self, truncate: bool) -> &mut Self {
        self.truncate = truncate;
        self
    }

    pub fn create(&mut self, create: bool) -> &mut Self {
        self.create = create;
        self
    }

    /// To return `AlreadyExists` if there is such a file.
    pub fn create_new(&mut self, create_new: bool) -> &mut Self {
        self.create_new = create_new;
        self
    }

    /// `InvalidInput` if the options contradict each other.
    pub fn open(&self, path: &str) -> Result<File> {
        block_on(self.open_async(path))
    }

    pub async fn open_async(&self, path: &str) -> Result<File> {
        let is_valid = (self.read || self.is_write())
            && (self.is_write() || !(self.truncate || self.is_create()))
            && !(self.append && self.truncate && !self.create_new);
        if is_valid { File::open_with(path, self).await } else { Err(Error::InvalidInput) }
    }

    pub fn is_read(&self) -> bool {
        self.read
    }

    /// Also to append.
    pub fn is_write(&self) -> bool {
        self.write || self.append
    }

    pub fn is_append(&self) -> bool {
        self.append
    }

    pub fn is_truncate(&self) -> bool {
        self.truncate
    }

    /// Also if it must not be there.
    pub fn is_create(&self) -> bool {
        self.create || self.create_new
    }

    pub fn is_create_new(&self) -> bool {
        self.create_new
    }
}

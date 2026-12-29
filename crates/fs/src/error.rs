/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::fmt;

use devkit::device;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Error {
    /// There is no such file, or nothing is mounted there.
    NotFound,
    AlreadyExists,
    NotADirectory,
    IsADirectory,
    DirectoryNotEmpty,
    /// The file is read-only, or was not opened for this.
    PermissionDenied,
    /// The medium cannot be written.
    ReadOnly,
    /// A path that is not absolute, a position before the start, options that
    /// contradict each other, or a directory to be moved into itself.
    InvalidInput,
    /// The file system cannot have such a name.
    InvalidFilename,
    StorageFull,
    /// The file system cannot have files of that size.
    FileTooLarge,
    /// A file cannot be renamed to another file system.
    CrossesDevices,
    /// What the file system stores contradicts itself.
    InvalidData,
    /// The file ends before the buffer is full.
    UnexpectedEof,
    /// The medium has no file system that is known.
    Unformatted,
    Unsupported,
    NoMemory,
    /// Something else has the device or the file open, or is mounted there.
    InUse,
    /// The medium was removed, or the file system unmounted.
    Removed,
    Device(device::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Error::NotFound => "not found",
            Error::AlreadyExists => "already exists",
            Error::NotADirectory => "not a directory",
            Error::IsADirectory => "is a directory",
            Error::DirectoryNotEmpty => "directory not empty",
            Error::PermissionDenied => "permission denied",
            Error::ReadOnly => "read-only medium",
            Error::InvalidInput => "invalid input",
            Error::InvalidFilename => "invalid file name",
            Error::StorageFull => "no space left",
            Error::FileTooLarge => "file too large",
            Error::CrossesDevices => "not on the same file system",
            Error::InvalidData => "invalid data",
            Error::UnexpectedEof => "unexpected end of file",
            Error::Unformatted => "no known file system",
            Error::Unsupported => "not supported",
            Error::NoMemory => "out of memory",
            Error::InUse => "in use",
            Error::Removed => "removed",
            Error::Device(error) => return write!(f, "device error: {error:?}"),
        })
    }
}

impl From<device::Error> for Error {
    fn from(error: device::Error) -> Self {
        match error {
            device::Error::Removed | device::Error::NoMedia => Error::Removed,
            device::Error::NoMemory => Error::NoMemory,
            device::Error::InUse => Error::InUse,
            device::Error::Unsupported => Error::Unsupported,
            error => Error::Device(error),
        }
    }
}

pub type Result<T> = core::result::Result<T, Error>;

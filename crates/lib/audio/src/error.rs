/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::alloc::AllocError;
use core::fmt;

use devkit::device;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    InvalidArgument,
    InvalidSize,
    InvalidState,
    /// The bitstream breaks its format.
    InvalidData,
    InvalidCrc,
    Unsupported,
    NoMemory,
    /// The audio device failed.
    Device(device::Error),
}

pub type Result<T> = core::result::Result<T, Error>;

impl From<AllocError> for Error {
    fn from(_: AllocError) -> Self {
        Self::NoMemory
    }
}

impl From<device::Error> for Error {
    fn from(error: device::Error) -> Self {
        Self::Device(error)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Device(error) => return write!(f, "audio device: {error:?}"),
            Self::InvalidArgument => "invalid argument",
            Self::InvalidSize => "invalid size",
            Self::InvalidState => "invalid state",
            Self::InvalidData => "invalid data",
            Self::InvalidCrc => "CRC mismatch",
            Self::Unsupported => "unsupported",
            Self::NoMemory => "out of memory",
        })
    }
}

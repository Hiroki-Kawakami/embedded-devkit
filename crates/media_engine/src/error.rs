/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::alloc::AllocError;
use core::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    /// A rectangle, a scale, a buffer or the data is not valid.
    InvalidArgument,
    /// The hardware cannot do it.
    Unsupported,
    NoMemory,
    /// The hardware made no progress.
    TimedOut,
    /// The hardware reported an error.
    Failed,
}

pub type Result<T> = core::result::Result<T, Error>;

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidArgument => "invalid argument",
            Self::Unsupported => "not supported by the hardware",
            Self::NoMemory => "out of memory",
            Self::TimedOut => "timed out",
            Self::Failed => "the hardware failed",
        })
    }
}

impl core::error::Error for Error {}

impl From<AllocError> for Error {
    fn from(_: AllocError) -> Self {
        Self::NoMemory
    }
}

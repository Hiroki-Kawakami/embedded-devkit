/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use crate::hal;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Error {
    /// An argument is out of its range, or does not suit the others.
    InvalidArgument,
    /// The device cannot do what was asked.
    Unsupported,
    /// Not enough memory of what was asked for.
    NoMemory,
    /// Something else has the part of the device.
    InUse,
    /// The device was removed, or the medium that was open.
    Removed,
    /// There is no medium in the device.
    NoMedia,
    /// The hardware that drives the device failed.
    Hardware(hal::Error),
}

pub type Result<T> = core::result::Result<T, Error>;

impl From<hal::Error> for Error {
    fn from(error: hal::Error) -> Self {
        Self::Hardware(error)
    }
}

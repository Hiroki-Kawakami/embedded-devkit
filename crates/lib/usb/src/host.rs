/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A port as a host: a thread enumerates what is plugged in, and applications
 * claim the interfaces of it.
 */

mod device;
mod enumeration;
mod stack;
#[cfg(test)]
pub(crate) mod tests;

use core::alloc::AllocError;

pub use device::{Device, DeviceId, Endpoint, Interface};
use devkit::hal;
pub use stack::{Event, Host, Watch};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Error {
    /// The device was unplugged.
    NoDevice,
    /// It has no such interface or alternate.
    NotFound,
    /// The interface is claimed, an `Endpoint` of it is still there, or the
    /// controller has no pipe left.
    InUse,
    InvalidArgument,
    /// The controller cannot reach such an endpoint.
    Unsupported,
    NoMemory,
    Timeout,
    /// The device refused the transfer. Endpoints other than the endpoint 0
    /// do until `clear_halt`.
    Stall,
    /// The device sent more than there was room for.
    Overflow,
    /// The device did not answer properly.
    Bus,
    /// What the device answered makes no sense.
    InvalidResponse,
}

pub type Result<T> = core::result::Result<T, Error>;

impl From<hal::Error> for Error {
    fn from(error: hal::Error) -> Self {
        match error {
            hal::Error::Closed => Self::NoDevice,
            hal::Error::InUse => Self::InUse,
            hal::Error::InvalidArgument => Self::InvalidArgument,
            hal::Error::Unsupported => Self::Unsupported,
            hal::Error::Timeout => Self::Timeout,
            hal::Error::Stall => Self::Stall,
            hal::Error::Overflow => Self::Overflow,
            _ => Self::Bus,
        }
    }
}

impl From<AllocError> for Error {
    fn from(_: AllocError) -> Self {
        Self::NoMemory
    }
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::alloc::AllocError;

use devkit::{device, thread};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    /// The configuration does not suit the display, or itself.
    InvalidArgument,
    /// The display has no format that the UI draws in.
    Unsupported,
    NoMemory,
    Display(device::Error),
    /// Also where there is no 2D accelerator, which the UI needs.
    Graphics(media_engine::Error),
    Thread(thread::SpawnError),
}

pub type Result<T> = core::result::Result<T, Error>;

impl From<AllocError> for Error {
    fn from(_: AllocError) -> Self {
        Self::NoMemory
    }
}

impl From<device::Error> for Error {
    fn from(error: device::Error) -> Self {
        Self::Display(error)
    }
}

impl From<media_engine::Error> for Error {
    fn from(error: media_engine::Error) -> Self {
        Self::Graphics(error)
    }
}

impl From<thread::SpawnError> for Error {
    fn from(error: thread::SpawnError) -> Self {
        Self::Thread(error)
    }
}

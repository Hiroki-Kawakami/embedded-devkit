/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The devices of a board, whatever drives them.
 */

pub mod audio;
pub mod block;
pub mod display;
mod error;
mod event;
mod grid;
pub mod input;
pub mod led;
mod mount;
pub mod netif;
mod registry;
pub mod sensor;
pub mod serial;
mod service;
pub mod touch;
pub mod usb;
pub mod wireless;

pub use error::{Error, Result};
pub use event::Event;
pub use grid::{Grid, Position};
pub use mount::{Direction, Mount};
pub use registry::{Device, DeviceClass, DeviceId, Watch};
pub use service::{restart, spawn, start};

#[cfg(test)]
pub(crate) fn started() {
    static START: std::sync::Once = std::sync::Once::new();
    START.call_once(|| start().unwrap());
}

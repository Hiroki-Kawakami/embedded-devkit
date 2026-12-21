/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The devices of a board, whatever drives them.
 */

pub mod display;
mod error;
mod grid;
pub mod input;
pub mod led;
pub mod netif;
mod registry;
pub mod serial;
mod service;
pub mod touch;
pub mod wireless;

pub use error::{Error, Result};
pub use grid::{Grid, Position};
pub use registry::{Change, Device, DeviceClass, DeviceId, Watch};
pub use service::{Config, spawn, start};

#[cfg(test)]
pub(crate) fn started() {
    static START: std::sync::Once = std::sync::Once::new();
    START.call_once(|| start(Config::default()).unwrap());
}

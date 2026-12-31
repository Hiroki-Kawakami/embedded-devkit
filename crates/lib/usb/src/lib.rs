/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * USB on the ports of a board. What a class has for each role is next to what
 * both share.
 */

#![cfg_attr(target_os = "none", no_std)]

extern crate alloc;

pub mod cdc;
pub mod descriptor;
pub mod device;
pub mod hid;
pub mod host;
pub mod msc;
pub mod request;
#[cfg(test)]
mod tests;

pub use devkit::hal::usb::{EndpointType, Setup, Speed};

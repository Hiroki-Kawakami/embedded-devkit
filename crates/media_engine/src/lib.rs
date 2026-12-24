/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Hardware that transforms, blends, fills and decodes pictures in memory.
 */

#![cfg_attr(not(test), no_std)]
#![cfg_attr(devkit_soc = "esp32p4", feature(allocator_ext))]
#![cfg_attr(not(devkit_soc = "esp32p4"), allow(dead_code))]

extern crate alloc;

#[cfg_attr(devkit_soc = "esp32p4", path = "backend/esp32p4.rs")]
#[cfg_attr(devkit_soc = "sim", path = "backend/sim.rs")]
#[cfg_attr(not(any(devkit_soc = "esp32p4", devkit_soc = "sim")), path = "backend/none.rs")]
mod backend;
mod decoder;
mod error;
mod header;
mod operation;
mod placement;

pub use decoder::{BUFFER_ALIGN, Decoder, Running, Strip, Strips};
pub use error::{Error, Result};
pub use header::{Header, Sampling};
pub use operation::{Alpha, Background, Blend, Fill, Job, Slot, Transform, Yuv, YuvRange, YuvStandard, blend, fill, transform};
pub use placement::Placement;

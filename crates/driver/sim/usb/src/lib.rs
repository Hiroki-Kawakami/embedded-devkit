/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The USB ports of the simulator: one that is a device, and one that is a host.
 */

#![no_std]

mod device;
mod host;

pub use device::SimUsb;
pub use host::SimUsbHost;

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The USB controllers of driver_sim_usb, whose cables are USB/IP: the device
 * is one to its clients, and the host is a client of its servers.
 */

mod client;
mod device;
#[path = "../../../../../crates/driver/sim/usb/src/device/protocol.rs"]
pub mod device_protocol;
mod host;
#[path = "../../../../../crates/driver/sim/usb/src/host/protocol.rs"]
pub mod host_protocol;
mod server;
mod usbip;

pub use device::UsbDevice;
pub use host::UsbHost;

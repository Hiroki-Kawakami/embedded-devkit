/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The two USB OTG controllers, each as a device or a host of the HAL.
 */

use devkit::hal::usb::Speed;
use devkit::time::Duration;
use driver_synopsys::dwc2::{device as dwc2_device, host as dwc2_host};

mod device;
mod full_speed;
mod high_speed;
mod host;
mod supply;

pub use device::UsbDevice;
pub(crate) use full_speed::restore_phys;
pub use full_speed::{FullSpeed, Pins};
pub use high_speed::HighSpeed;
pub use host::UsbHost;
pub use supply::Supply;

/// What handles the interrupt, and its argument.
type Handler = (unsafe fn(*mut ()), *mut ());

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Device,
    Host,
}

/// A controller that is clocked, and taken until this is dropped, in either
/// role.
pub trait Port: Send + Sync + 'static {
    const SPEED: Speed;
    /// The memory for the DMA of a device.
    const DMA_BYTES: usize;
    /// How long nothing is at the pads as the PHY changes.
    const UNPLUGGED: Duration;

    fn device() -> &'static dwc2_device::Controller;
    fn host() -> &'static dwc2_host::Controller;

    /// Gives the controller its PHY.
    fn attach(&self, role: Role);
    fn detach(&self);
}

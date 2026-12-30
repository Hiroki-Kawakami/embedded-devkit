/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What drivers use of the hardware, whatever implements it.
 */

pub mod flash;
pub mod gpio;
pub mod i2c;
pub mod i2s;
pub mod mipi_dsi;
pub mod pwm;
pub mod sdio;
pub mod sdmmc;
pub mod spi;
pub mod usb;
pub mod wlan;

#[cfg(test)]
mod tests;

use crate::claim::InUse;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Error {
    /// Something else has the part of the hardware.
    InUse,
    /// An argument is out of its range, or does not suit the others.
    InvalidArgument,
    /// Nothing acknowledged the address.
    AddressNack,
    /// A byte that was written was not acknowledged.
    DataNack,
    /// Another controller took the bus.
    ArbitrationLost,
    /// The hardware, or how it is set up, cannot do what was asked.
    Unsupported,
    /// The bus made no progress for too long. What was going on is stopped.
    Timeout,
    /// The hardware reported another error.
    Bus,
    /// The endpoint is not open, or was closed during the transfer: by the
    /// host, a reset or a control transfer that came first. At a host, the
    /// device is gone.
    Closed,
    /// The device refused the transfer.
    Stall,
    /// More came than there was room for.
    Overflow,
}

pub type Result<T> = core::result::Result<T, Error>;

impl From<InUse> for Error {
    fn from(_: InUse) -> Self {
        Self::InUse
    }
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::borrow::Cow;

use devkit::device::input::Usage;
use devkit::hal::Result;
use devkit::time::Duration;

use super::controls::Controls;
use super::{BootProtocol, Function};
use crate::Setup;
use crate::device::ConfigBuilder;

/// 5 buttons, X and Y in 16 bits each, the wheel and the one that goes
/// sideways.
#[rustfmt::skip]
const DESCRIPTOR: &[u8] = &[
    0x05, 0x01, 0x09, 0x02, 0xa1, 0x01, 0x09, 0x01, 0xa1, 0x00,
    0x05, 0x09, 0x19, 0x01, 0x29, 0x05, 0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95, 0x05, 0x81, 0x02,
    0x75, 0x03, 0x95, 0x01, 0x81, 0x01,
    0x05, 0x01, 0x16, 0x01, 0x80, 0x26, 0xff, 0x7f, 0x75, 0x10, 0x95, 0x02, 0x09, 0x30, 0x09, 0x31, 0x81, 0x06,
    0x15, 0x81, 0x25, 0x7f, 0x75, 0x08, 0x95, 0x01, 0x09, 0x38, 0x81, 0x06,
    0x05, 0x0c, 0x0a, 0x38, 0x02, 0x81, 0x06,
    0xc0, 0xc0,
];

/// A mouse. The buttons that are held are released when the host is gone. Each
/// call returns once the host has it, or with `Closed` if there is none, and
/// with `InvalidArgument` for what the descriptor does not have.
pub struct Mouse(Controls);

impl Default for Mouse {
    fn default() -> Self {
        Self::new()
    }
}

impl Mouse {
    /// With 5 buttons and both wheels.
    pub fn new() -> Self {
        Self::with_descriptor(DESCRIPTOR).unwrap()
    }

    /// With the buttons and relative axes that this report descriptor has. `None`
    /// if it is malformed, or has an array of buttons that cannot tell that none
    /// is held.
    pub fn with_descriptor(descriptor: impl Into<Cow<'static, [u8]>>) -> Option<Self> {
        Controls::new(descriptor.into()).map(Self)
    }

    /// Whether a host that reads no report descriptors, such as firmware, can
    /// use the mouse. It gets 3 buttons and no wheels. `new` does not have it.
    pub fn boot_protocol(mut self, has_it: bool) -> Self {
        self.0.hid.boot_protocol = has_it.then_some(BootProtocol::Mouse);
        self
    }

    /// See `Hid::interval`.
    pub fn interval(mut self, interval: Duration) -> Self {
        self.0.hid.interval = interval;
        self
    }

    /// From 1: left, right, middle, back and forward, then any others.
    pub async fn press(&self, button: u8) -> Result<()> {
        self.0.set(Usage::button(button.into()), true).await
    }

    pub async fn release(&self, button: u8) -> Result<()> {
        self.0.set(Usage::button(button.into()), false).await
    }

    /// To the right and down. In more than one report if it is further than one
    /// can tell.
    pub async fn move_by(&self, x: i16, y: i16) -> Result<()> {
        self.0.move_by([(Usage::X, x.into()), (Usage::Y, y.into())]).await
    }

    /// Away from the user, and to the right, as `move_by`.
    pub async fn scroll(&self, wheel: i16, pan: i16) -> Result<()> {
        self.0.move_by([(Usage::WHEEL, wheel.into()), (Usage::PAN, pan.into())]).await
    }
}

impl Function for Mouse {
    fn describe(&mut self, config: &mut ConfigBuilder<'_>) {
        self.0.hid.describe(config);
    }

    fn unconfigured(&self) {
        self.0.forget();
        self.0.hid.unconfigured();
    }

    fn control(&self, request: &Setup, data: &mut [u8]) -> Option<usize> {
        self.0.hid.control(request, data)
    }
}

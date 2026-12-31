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

/// The report of the boot protocol, which is so the same for both: the
/// modifiers, a reserved byte and 6 keys.
#[rustfmt::skip]
const DESCRIPTOR: &[u8] = &[
    0x05, 0x01, 0x09, 0x06, 0xa1, 0x01,
    0x05, 0x07, 0x19, 0xe0, 0x29, 0xe7, 0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95, 0x08, 0x81, 0x02,
    0x75, 0x08, 0x95, 0x01, 0x81, 0x01,
    0x95, 0x06, 0x26, 0xff, 0x00, 0x19, 0x00, 0x2a, 0xff, 0x00, 0x81, 0x00,
    0xc0,
];

/// A keyboard. The keys that are held are released when the host is gone.
pub struct Keyboard(Controls);

impl Default for Keyboard {
    fn default() -> Self {
        Self::new()
    }
}

impl Keyboard {
    /// With the modifiers and 6 other keys at a time, and the boot protocol.
    pub fn new() -> Self {
        Self::with_descriptor(DESCRIPTOR).unwrap().boot_protocol(true)
    }

    /// With the keys that this report descriptor has, in one or more reports,
    /// also those of other pages. `None` if it is malformed, or has an array of
    /// keys that cannot tell that none is held.
    pub fn with_descriptor(descriptor: impl Into<Cow<'static, [u8]>>) -> Option<Self> {
        Controls::new(descriptor.into()).map(Self)
    }

    /// Whether a host that reads no report descriptors, such as firmware, can
    /// use the keyboard. It gets the modifiers and 6 other keys.
    pub fn boot_protocol(mut self, has_it: bool) -> Self {
        self.0.hid.boot_protocol = has_it.then_some(BootProtocol::Keyboard);
        self
    }

    /// See `Hid::interval`.
    pub fn interval(mut self, interval: Duration) -> Self {
        self.0.hid.interval = interval;
        self
    }

    /// Returns once the host has it, or with `Closed` if there is none.
    /// `InvalidArgument` if the descriptor does not have the key. While more are
    /// held than an array of keys has room for, the host is told that they are
    /// too many, or of the first ones if the array has no usage for that.
    pub async fn press(&self, key: Usage) -> Result<()> {
        self.0.set(key, true).await
    }

    pub async fn release(&self, key: Usage) -> Result<()> {
        self.0.set(key, false).await
    }

    pub async fn release_all(&self) -> Result<()> {
        self.0.release_all().await
    }
}

impl Function for Keyboard {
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

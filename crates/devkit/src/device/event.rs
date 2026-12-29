/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

/// What `watch` hears of a device. The device itself tells the rest.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Event {
    DeviceAdded,
    DeviceRemoved,
    /// There is a medium to open in a block device.
    MediaInserted,
    MediaRemoved,
    /// A network interface can send and receive.
    LinkUp,
    LinkDown,
    /// Something is in the headphone jack of an audio device.
    HeadphoneInserted,
    HeadphoneRemoved,
}

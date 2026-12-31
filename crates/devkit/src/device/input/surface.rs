/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Touch panels and pads, which report where fingers are.
 */

use super::Info;
use crate::device::display::Size;
use crate::device::{DeviceId, Error, Result};

/// A finger, where the chip saw it. `id` stays the same while it touches.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct Contact {
    pub x: u16,
    pub y: u16,
    pub id: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ChipAxis {
    X,
    Y,
}

/// An axis of the display, from an axis of the chip.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MappingAxis {
    pub from: ChipAxis,
    /// The chip's coordinates of the display's edge at 0 and of its far edge
    /// on this axis, the greater first if the axis is mirrored.
    pub edges: (u16, u16),
}

/// Where a touch panel is on a display, before the display's picture is
/// turned.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Mapping {
    pub display: DeviceId,
    pub x: MappingAxis,
    pub y: MappingAxis,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Surface {
    /// The chip reports `0..size.width` and `0..size.height`.
    pub size: Size,
    pub max_contacts: u8,
    /// `None` for a pad that is on no display.
    pub display: Option<Mapping>,
}

impl Surface {
    pub(super) fn check(&self) -> Result<()> {
        if self.max_contacts == 0 {
            return Err(Error::InvalidArgument);
        }
        let Some(mapping) = self.display else { return Ok(()) };
        if mapping.x.from == mapping.y.from {
            return Err(Error::InvalidArgument);
        }
        for axis in [mapping.x, mapping.y] {
            let length = match axis.from {
                ChipAxis::X => self.size.width,
                ChipAxis::Y => self.size.height,
            };
            let (a, b) = axis.edges;
            if a == b || a.max(b) > length {
                return Err(Error::InvalidArgument);
            }
        }
        Ok(())
    }
}

/// Those whose contacts are on a display.
pub fn on_display() -> impl Fn(Info<'_>) -> bool {
    |info| info.surface.is_some_and(|surface| surface.display.is_some())
}

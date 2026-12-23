/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use devkit_gfx::Rotation;

devkit::bitflags! {
    /// The turns a screen can be shown at. `R0` to `R270` are the panel's own,
    /// so which of them is upright differs by board; `PORTRAIT` and `LANDSCAPE`
    /// mean the shape on any board. `CURRENT` keeps the turn the screen found.
    pub struct Rotations: u8 {
        const R0 = 1 << 0;
        const R90 = 1 << 1;
        const R180 = 1 << 2;
        const R270 = 1 << 3;
        const PORTRAIT = 1 << 4;
        const LANDSCAPE = 1 << 5;
        const CURRENT = 1 << 6;
        const ALL = 0b1111;
    }
}

impl Default for Rotations {
    fn default() -> Self {
        Self::ALL
    }
}

const TURNS: [(Rotation, Rotations); 4] =
    [(Rotation::R0, Rotations::R0), (Rotation::R90, Rotations::R90), (Rotation::R180, Rotations::R180), (Rotation::R270, Rotations::R270)];

impl Rotations {
    fn allows(self, rotation: Rotation, panel: (i16, i16)) -> bool {
        let (_, bit) = TURNS.into_iter().find(|(r, _)| *r == rotation).unwrap_or((Rotation::R0, Self::R0));
        let tall = (panel.1 >= panel.0) != rotation.swaps_axes();
        self.contains(bit) || self.contains(Self::PORTRAIT) && tall || self.contains(Self::LANDSCAPE) && !tall
    }

    /// What to show, given what was asked for and what shows now.
    pub(crate) fn pick(self, requested: Rotation, current: Rotation, panel: (i16, i16)) -> Rotation {
        if self.contains(Self::CURRENT) {
            return current;
        }
        if self.allows(requested, panel) {
            return requested;
        }
        if self.allows(current, panel) {
            return current;
        }
        TURNS.into_iter().map(|(r, _)| r).find(|r| self.allows(*r, panel)).unwrap_or(current)
    }
}

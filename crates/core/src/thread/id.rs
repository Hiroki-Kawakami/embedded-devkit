/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

/// A thread's number, and how many had it before. Unlike a pointer, it can be
/// kept after the thread has ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct ThreadId(u32);

impl ThreadId {
    pub const BITS: u32 = 29;
    const SLOT_BITS: u32 = 8;

    /// No thread: its number is never given to one.
    pub const NONE: Self = Self((1 << Self::BITS) - 1);

    /// The first thread, also before the kernel is running.
    #[cfg(target_os = "none")]
    pub const MAIN: Self = Self::new(0, 0);

    /// Drops the bits of `generation` that do not fit.
    pub const fn new(slot: u8, generation: u32) -> Self {
        Self((generation << Self::SLOT_BITS | slot as u32) & Self::NONE.0)
    }

    pub const fn slot(self) -> u8 {
        self.0 as u8
    }

    pub const fn bits(self) -> u32 {
        self.0
    }

    pub const fn from_bits(bits: u32) -> Self {
        Self(bits)
    }
}

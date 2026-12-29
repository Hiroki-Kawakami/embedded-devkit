/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Helpers that take the same time whatever secret values they are given.
 */

use core::ops::{BitAnd, BitOr, BitXor, Not};
use core::sync::atomic::{Ordering, compiler_fence};

/// A secret condition: 0 or 1, combined without branches.
#[derive(Clone, Copy, Debug)]
pub struct Choice(u8);

impl Choice {
    pub const TRUE: Choice = Choice(1);
    pub const FALSE: Choice = Choice(0);

    /// `bit` must be 0 or 1.
    pub fn new(bit: u8) -> Self {
        Choice(core::hint::black_box(bit))
    }

    /// All ones when true, else zero.
    pub fn mask(self) -> u32 {
        (self.0 as u32).wrapping_neg()
    }

    /// Reveals the condition, for where taking another path does not leak a secret.
    pub fn reveal(self) -> bool {
        core::hint::black_box(self.0) == 1
    }
}

impl BitAnd for Choice {
    type Output = Choice;
    fn bitand(self, rhs: Choice) -> Choice {
        Choice(self.0 & rhs.0)
    }
}

impl BitOr for Choice {
    type Output = Choice;
    fn bitor(self, rhs: Choice) -> Choice {
        Choice(self.0 | rhs.0)
    }
}

impl BitXor for Choice {
    type Output = Choice;
    fn bitxor(self, rhs: Choice) -> Choice {
        Choice(self.0 ^ rhs.0)
    }
}

impl Not for Choice {
    type Output = Choice;
    fn not(self) -> Choice {
        Choice(self.0 ^ 1)
    }
}

/// Takes the same time for any contents of equal-length inputs.
pub fn eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b) {
        diff |= x ^ y;
    }
    core::hint::black_box(diff) == 0
}

/// Whether the big-endian `a` is below `b`, of the same length.
pub fn less_be(a: &[u8], b: &[u8]) -> Choice {
    assert_eq!(a.len(), b.len());
    let mut borrow = 0u32;
    for (&x, &y) in a.iter().zip(b).rev() {
        borrow = ((x as u32).wrapping_sub(y as u32).wrapping_sub(borrow) >> 31) & 1;
    }
    Choice::new(borrow as u8)
}

/// Copies `b` into `a` when `choice` is true.
pub fn assign_if(choice: Choice, a: &mut [u8], b: &[u8]) {
    let mask = choice.mask() as u8;
    for (x, &y) in a.iter_mut().zip(b) {
        *x ^= mask & (*x ^ y);
    }
}

/// Clears `data` in a way the optimizer cannot drop.
pub fn zeroize(data: &mut [u8]) {
    for byte in data.iter_mut() {
        unsafe { core::ptr::write_volatile(byte, 0) };
    }
    compiler_fence(Ordering::SeqCst);
}

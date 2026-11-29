/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use devkit_core::reg::{RW, Reg, W};

const SET: usize = 0x2000;
const CLEAR: usize = 0x3000;

/// Sets or clears the bits that `f` sets, in one write that leaves the others
/// alone. Not for the registers of SIO, SSI and PPB, which do not support it.
pub trait AtomicBits<T> {
    fn set_bits(self, f: impl FnOnce(&mut T));
    fn clear_bits(self, f: impl FnOnce(&mut T));
}

impl<T: Copy + Default> AtomicBits<T> for Reg<T, RW> {
    #[inline(always)]
    fn set_bits(self, f: impl FnOnce(&mut T)) {
        unsafe { Reg::<T, W>::new(self.address() + SET) }.write(f);
    }

    #[inline(always)]
    fn clear_bits(self, f: impl FnOnce(&mut T)) {
        unsafe { Reg::<T, W>::new(self.address() + CLEAR) }.write(f);
    }
}

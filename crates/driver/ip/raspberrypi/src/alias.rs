/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The aliases of the bus that set or clear bits of a register in one write.
 */

use devkit_core::reg::{RW, Reg, W};

const SET: usize = 0x2000;
const CLEAR: usize = 0x3000;

/// Sets or clears the bits that `f` sets, in one write that leaves the others
/// alone. Only for peripherals on the bus that has these aliases: not SIO, nor
/// the registers of the cores.
pub trait AliasBits<T> {
    fn set_bits(self, f: impl FnOnce(&mut T));
    fn clear_bits(self, f: impl FnOnce(&mut T));
}

impl<T: Copy + Default> AliasBits<T> for Reg<T, RW> {
    #[inline(always)]
    fn set_bits(self, f: impl FnOnce(&mut T)) {
        unsafe { Reg::<T, W>::new(self.address() + SET) }.write(f);
    }

    #[inline(always)]
    fn clear_bits(self, f: impl FnOnce(&mut T)) {
        unsafe { Reg::<T, W>::new(self.address() + CLEAR) }.write(f);
    }
}

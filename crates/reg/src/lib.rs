/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Access to memory-mapped registers, for the generated definitions of a SoC.
 */

#![cfg_attr(not(test), no_std)]

use core::marker::PhantomData;
use core::ptr::{with_exposed_provenance, with_exposed_provenance_mut};

/// Read-only.
pub struct R;
/// Write-only.
pub struct W;
/// Readable and writable.
pub struct RW;

pub trait Read {}
impl Read for R {}
impl Read for RW {}

pub trait Write {}
impl Write for W {}
impl Write for RW {}

/// A register holding a `T`.
pub struct Reg<T, A> {
    address: usize,
    _type: PhantomData<(T, A)>,
}

// Not derived, which would require `A: Copy`.
impl<T, A> Clone for Reg<T, A> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T, A> Copy for Reg<T, A> {}

impl<T: Copy, A> Reg<T, A> {
    /// # Safety
    /// `address` must be that of a register of this type and access.
    pub const unsafe fn new(address: usize) -> Self {
        Self { address, _type: PhantomData }
    }

    pub const fn address(self) -> usize {
        self.address
    }
}

impl<T: Copy, A: Read> Reg<T, A> {
    #[inline(always)]
    pub fn read(self) -> T {
        unsafe { with_exposed_provenance::<T>(self.address).read_volatile() }
    }
}

impl<T: Copy, A: Write> Reg<T, A> {
    #[inline(always)]
    pub fn write_value(self, value: T) {
        unsafe { with_exposed_provenance_mut::<T>(self.address).write_volatile(value) }
    }
}

impl<T: Copy + Default, A: Write> Reg<T, A> {
    /// Writes the value `f` makes from all zeros, which is not necessarily the
    /// reset value.
    #[inline(always)]
    pub fn write(self, f: impl FnOnce(&mut T)) {
        let mut value = T::default();
        f(&mut value);
        self.write_value(value);
    }
}

impl<T: Copy, A: Read + Write> Reg<T, A> {
    /// Not atomic. Writes back every field as read, so it also clears the
    /// write-1-to-clear fields that are set.
    #[inline(always)]
    pub fn modify(self, f: impl FnOnce(&mut T)) {
        let mut value = self.read();
        f(&mut value);
        self.write_value(value);
    }
}

const fn mask(width: u32) -> u32 {
    u32::MAX >> (32 - width)
}

/// The field of `width` bits from bit `lsb` of a register value.
#[inline(always)]
pub const fn get(register: u32, lsb: u32, width: u32) -> u32 {
    register >> lsb & mask(width)
}

/// Sets that field. Bits of `value` beyond `width` are dropped, and panic with
/// debug assertions.
#[inline(always)]
pub const fn set(register: &mut u32, lsb: u32, width: u32, value: u32) {
    debug_assert!(value <= mask(width));
    *register = *register & !(mask(width) << lsb) | (value & mask(width)) << lsb;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields() {
        let mut value = 0xffff_ffff;
        set(&mut value, 4, 8, 0x5a);
        assert_eq!(value, 0xffff_f5af);
        assert_eq!(get(value, 4, 8), 0x5a);
        set(&mut value, 0, 32, 0x1234_5678);
        assert_eq!(get(value, 0, 32), 0x1234_5678);
        set(&mut value, 31, 1, 1);
        assert_eq!(value, 0x9234_5678);
    }

    #[test]
    #[should_panic]
    fn too_large_for_the_field() {
        set(&mut 0, 4, 8, 0x100);
    }

    #[test]
    fn access() {
        let mut memory = 0x0000_00f0u32;
        let reg = unsafe { Reg::<u32, RW>::new((&raw mut memory).expose_provenance()) };
        reg.modify(|w| *w |= 0xf);
        assert_eq!(reg.read(), 0xff);
        reg.write(|w| *w |= 0x100);
        assert_eq!(reg.read(), 0x100);
    }
}

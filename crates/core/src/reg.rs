/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Access to memory-mapped registers, for the generated definitions of a SoC and
 * those that drivers write with `reg_block!` and `reg_fields!`.
 */

use core::marker::PhantomData;
use core::ptr::{with_exposed_provenance, with_exposed_provenance_mut};

#[doc(hidden)]
pub use devkit_macros::reg_field as __reg_field;

pub use crate::{reg_block, reg_fields};

/// Defines blocks of registers: a type made from a block's address, with a method
/// for the `Reg` of each, at its offset. `name[count; stride]` is an array whose
/// method takes the index, and `name[first..end; stride]` one that starts at `first`.
///
/// ```ignore
/// reg_block! {
///     pub struct Timer {
///         0x00 ctrl: RW Ctrl,
///         0x10 compare[4; 0x4]: RW Compare,
///     }
/// }
/// ```
#[macro_export]
macro_rules! reg_block {
    ($(
        $(#[$meta:meta])*
        $vis:vis struct $name:ident {
            $($offset:literal $reg:ident $([$($index:tt)*])? : $access:ident $ty:ty),* $(,)?
        }
    )*) => {
        $(
            $(#[$meta])*
            #[derive(Clone, Copy)]
            $vis struct $name {
                address: usize,
            }

            impl $name {
                /// # Safety
                /// `address` must be that of such a block.
                pub const unsafe fn new(address: usize) -> Self {
                    Self { address }
                }

                $($crate::reg_block!(@reg $offset $reg [$($($index)*)?] : $access $ty);)*
            }
        )*
    };
    (@reg $offset:literal $reg:ident [] : $access:ident $ty:ty) => {
        pub const fn $reg(self) -> $crate::reg::Reg<$ty, $crate::reg::$access> {
            let address = self.address + $offset;
            unsafe { $crate::reg::Reg::new(address) }
        }
    };
    (@reg $offset:literal $reg:ident [$count:literal; $stride:literal] : $access:ident $ty:ty) => {
        pub const fn $reg(self, n: usize) -> $crate::reg::Reg<$ty, $crate::reg::$access> {
            assert!(n < $count);
            let address = self.address + $offset + n * $stride;
            unsafe { $crate::reg::Reg::new(address) }
        }
    };
    (@reg $offset:literal $reg:ident [$first:literal .. $end:literal; $stride:literal] : $access:ident $ty:ty) => {
        pub const fn $reg(self, n: usize) -> $crate::reg::Reg<$ty, $crate::reg::$access> {
            assert!($first <= n && n < $end);
            let address = self.address + $offset + (n - $first) * $stride;
            unsafe { $crate::reg::Reg::new(address) }
        }
    };
}

/// Defines values of registers: a `u32` with a getter and a `set_` setter for
/// each field. `name[msb:lsb]` is a `u32` of those bits, and `name[bit]` a `bool`.
///
/// ```ignore
/// reg_fields! {
///     pub struct Ctrl {
///         prescale[7:0],
///         enable[31],
///     }
/// }
/// ```
#[macro_export]
macro_rules! reg_fields {
    ($(
        $(#[$meta:meta])*
        $vis:vis struct $name:ident {
            $($field:ident [$($bits:tt)*]),* $(,)?
        }
    )*) => {
        $(
            $(#[$meta])*
            #[derive(Clone, Copy, Default, PartialEq, Eq)]
            #[repr(transparent)]
            $vis struct $name(pub u32);

            impl $name {
                $($crate::reg_fields!(@field $field [$($bits)*]);)*
            }

            const _: () = {
                $($crate::reg_fields!(@check [$($bits)*]);)*
            };
        )*
    };
    (@field $field:ident [$msb:literal : $lsb:literal]) => {
        $crate::reg::__reg_field!($crate, $field, $msb, $lsb);
    };
    (@field $field:ident [$bit:literal]) => {
        $crate::reg::__reg_field!($crate, $field, $bit);
    };
    (@check [$msb:literal : $lsb:literal]) => {
        assert!($lsb <= $msb && $msb < 32, "a field is bits msb:lsb of 0 to 31");
    };
    (@check [$bit:literal]) => {
        assert!($bit < 32, "a field is a bit of 0 to 31");
    };
}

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

    reg_block! {
        struct Block {
            0x0 first: RW Value,
            0x4 status: R Value,
            0x8 array[2; 0x4]: W Value,
            0x10 numbered[1..3; 0x4]: RW Value,
        }
    }

    reg_fields! {
        struct Value {
            low[3:0],
            flag[4],
            top[31:28],
        }
    }

    #[test]
    fn defined_fields() {
        let mut value = Value(0);
        value.set_low(0xa);
        value.set_flag(true);
        value.set_top(0xf);
        assert_eq!(value.0, 0xf000_001a);
        assert_eq!((value.low(), value.flag(), value.top()), (0xa, true, 0xf));
        value.set_flag(false);
        assert_eq!(value.0, 0xf000_000a);
    }

    #[test]
    fn defined_block() {
        let mut memory = [0u32; 6];
        let block = unsafe { Block::new((&raw mut memory).expose_provenance()) };
        block.first().modify(|w| w.set_low(5));
        block.array(1).write(|w| w.set_flag(true));
        block.numbered(2).write(|w| w.set_top(1));
        assert_eq!(memory, [5, 0, 0, 0x10, 0, 0x1000_0000]);
        assert_eq!(block.status().address(), block.first().address() + 4);
    }

    #[test]
    #[should_panic]
    fn index_beyond_the_array() {
        let block = unsafe { Block::new(0) };
        block.numbered(3);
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

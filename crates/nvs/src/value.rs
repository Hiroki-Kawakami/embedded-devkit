/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::string::String;
use alloc::vec::Vec;

mod sealed {
    pub trait Sealed {}
}

/// The types that are stored as they are: integers, strings and bytes.
pub trait Raw: sealed::Sealed + Sized {
    #[doc(hidden)]
    const KIND: u8;
    #[doc(hidden)]
    fn encode(&self, out: &mut Vec<u8>);
    #[doc(hidden)]
    fn decode(bytes: &[u8]) -> Option<Self>;
}

/// A type that is stored as a `Raw` one. Implement it to store the types of
/// an application, such as enums.
pub trait Value: Sized {
    type Raw: Raw;

    /// None for a value that is not valid, as one stored by an older program
    /// may be.
    fn from_raw(raw: Self::Raw) -> Option<Self>;

    fn to_raw(&self) -> Self::Raw;
}

macro_rules! integers {
    ($($ty:ty = $kind:literal),*) => {
        $(
            impl sealed::Sealed for $ty {}

            impl Raw for $ty {
                const KIND: u8 = $kind;

                fn encode(&self, out: &mut Vec<u8>) {
                    out.extend_from_slice(&self.to_le_bytes());
                }

                fn decode(bytes: &[u8]) -> Option<Self> {
                    Some(<$ty>::from_le_bytes(bytes.try_into().ok()?))
                }
            }

            impl Value for $ty {
                type Raw = $ty;

                fn from_raw(raw: $ty) -> Option<Self> {
                    Some(raw)
                }

                fn to_raw(&self) -> $ty {
                    *self
                }
            }
        )*
    };
}

integers!(u8 = 0x01, i8 = 0x02, u16 = 0x03, i16 = 0x04, u32 = 0x05, i32 = 0x06, u64 = 0x07, i64 = 0x08);

impl sealed::Sealed for String {}

impl Raw for String {
    const KIND: u8 = 0x10;

    fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(self.as_bytes());
    }

    fn decode(bytes: &[u8]) -> Option<Self> {
        String::from_utf8(bytes.to_vec()).ok()
    }
}

impl Value for String {
    type Raw = String;

    fn from_raw(raw: String) -> Option<Self> {
        Some(raw)
    }

    fn to_raw(&self) -> String {
        self.clone()
    }
}

impl sealed::Sealed for Vec<u8> {}

impl Raw for Vec<u8> {
    const KIND: u8 = 0x20;

    fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(self);
    }

    fn decode(bytes: &[u8]) -> Option<Self> {
        Some(bytes.to_vec())
    }
}

impl Value for Vec<u8> {
    type Raw = Vec<u8>;

    fn from_raw(raw: Vec<u8>) -> Option<Self> {
        Some(raw)
    }

    fn to_raw(&self) -> Vec<u8> {
        self.clone()
    }
}

impl Value for bool {
    type Raw = u8;

    fn from_raw(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }

    fn to_raw(&self) -> u8 {
        *self as u8
    }
}

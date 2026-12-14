/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Hashes, MACs, key derivation, ciphers and P-256, in software.
 */

#![cfg_attr(not(test), no_std)]

extern crate alloc;

pub mod aes;
pub mod crc32;
pub mod ct;
pub mod hash;
pub mod kdf;
pub mod mac;
pub mod p256;
pub mod rc4;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    /// A key, nonce, tag or input of a length the algorithm does not take.
    InvalidLength,
    /// The tag or integrity check value does not match.
    Integrity,
}

pub type Result<T> = core::result::Result<T, Error>;

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::vec::Vec;

use super::Aes;
use crate::ct;
use crate::{Error, Result};

const IV: [u8; 8] = [0xa6; 8];

/// AES key wrap of `plain`, a multiple of 8 bytes and at least 16; 8 bytes longer.
pub fn wrap(kek: &Aes, plain: &[u8]) -> Result<Vec<u8>> {
    if plain.len() < 16 || !plain.len().is_multiple_of(8) {
        return Err(Error::InvalidLength);
    }
    let n = plain.len() / 8;
    let mut out = Vec::with_capacity(plain.len() + 8);
    out.extend_from_slice(&IV);
    out.extend_from_slice(plain);
    let mut block = [0u8; 16];
    for j in 0..6 {
        for i in 1..=n {
            block[..8].copy_from_slice(&out[..8]);
            block[8..].copy_from_slice(&out[8 * i..8 * i + 8]);
            kek.encrypt_block(&mut block);
            let t = ((n * j + i) as u64).to_be_bytes();
            for (a, (b, t)) in out[..8].iter_mut().zip(block[..8].iter().zip(t)) {
                *a = b ^ t;
            }
            out[8 * i..8 * i + 8].copy_from_slice(&block[8..]);
        }
    }
    ct::zeroize(&mut block);
    Ok(out)
}

/// Fails with `Integrity` if `wrapped` was not wrapped with this key.
pub fn unwrap(kek: &Aes, wrapped: &[u8]) -> Result<Vec<u8>> {
    if wrapped.len() < 24 || !wrapped.len().is_multiple_of(8) {
        return Err(Error::InvalidLength);
    }
    let n = wrapped.len() / 8 - 1;
    let mut a: [u8; 8] = wrapped[..8].try_into().unwrap();
    let mut r = wrapped[8..].to_vec();
    let mut block = [0u8; 16];
    for j in (0..6).rev() {
        for i in (1..=n).rev() {
            let t = ((n * j + i) as u64).to_be_bytes();
            for ((b, a), t) in block[..8].iter_mut().zip(a).zip(t) {
                *b = a ^ t;
            }
            block[8..].copy_from_slice(&r[8 * (i - 1)..8 * i]);
            kek.decrypt_block(&mut block);
            a.copy_from_slice(&block[..8]);
            r[8 * (i - 1)..8 * i].copy_from_slice(&block[8..]);
        }
    }
    ct::zeroize(&mut block);
    if !ct::eq(&a, &IV) {
        ct::zeroize(&mut r);
        return Err(Error::Integrity);
    }
    Ok(r)
}

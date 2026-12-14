/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use super::{Aes, ctr32};
use crate::ct;
use crate::{Error, Result};

struct Ghash {
    h: u128,
    y: u128,
}

impl Ghash {
    fn new(aes: &Aes) -> Self {
        let mut h = [0u8; 16];
        aes.encrypt_block(&mut h);
        Self { h: u128::from_be_bytes(h), y: 0 }
    }

    fn mul(&mut self) {
        let mut z = 0u128;
        let mut v = self.h;
        for i in (0..128).rev() {
            z ^= v & ((self.y >> i) & 1).wrapping_neg();
            v = (v >> 1) ^ ((0xe1 << 120) & (v & 1).wrapping_neg());
        }
        self.y = z;
    }

    fn absorb(&mut self, data: &[u8]) {
        for chunk in data.chunks(16) {
            let mut block = [0u8; 16];
            block[..chunk.len()].copy_from_slice(chunk);
            self.y ^= u128::from_be_bytes(block);
            self.mul();
        }
    }

    fn lengths(&mut self, aad: usize, data: usize) {
        self.y ^= ((aad as u128 * 8) << 64) | (data as u128 * 8);
        self.mul();
    }
}

fn j0(aes: &Aes, iv: &[u8]) -> [u8; 16] {
    if iv.len() == 12 {
        let mut j = [0u8; 16];
        j[..12].copy_from_slice(iv);
        j[15] = 1;
        return j;
    }
    let mut g = Ghash::new(aes);
    g.absorb(iv);
    g.lengths(0, iv.len());
    g.y.to_be_bytes()
}

fn tag(aes: &Aes, iv: &[u8], aad: &[u8], cipher: &[u8]) -> ([u8; 16], [u8; 16]) {
    let mut g = Ghash::new(aes);
    g.absorb(aad);
    g.absorb(cipher);
    g.lengths(aad.len(), cipher.len());
    let j = j0(aes, iv);
    let mut t = j;
    aes.encrypt_block(&mut t);
    let s = g.y.to_be_bytes();
    for (t, s) in t.iter_mut().zip(s) {
        *t ^= s;
    }
    (t, j)
}

fn inc32(j: &[u8; 16]) -> [u8; 16] {
    let mut c = *j;
    let n = u32::from_be_bytes(c[12..].try_into().unwrap()).wrapping_add(1);
    c[12..].copy_from_slice(&n.to_be_bytes());
    c
}

/// GCM in place with a 16-byte tag; `iv` of any nonzero length, 12 bytes usually.
pub fn gcm_encrypt(aes: &Aes, iv: &[u8], aad: &[u8], data: &mut [u8]) -> Result<[u8; 16]> {
    if iv.is_empty() {
        return Err(Error::InvalidLength);
    }
    let mut ctr = inc32(&j0(aes, iv));
    ctr32(aes, &mut ctr, data);
    Ok(tag(aes, iv, aad, data).0)
}

/// Decrypts in place if `tag` checks; else fails with `Integrity`, leaving `data` as it was.
pub fn gcm_decrypt(aes: &Aes, iv: &[u8], aad: &[u8], data: &mut [u8], tag_in: &[u8; 16]) -> Result<()> {
    if iv.is_empty() {
        return Err(Error::InvalidLength);
    }
    let (t, j) = tag(aes, iv, aad, data);
    if !ct::eq(&t, tag_in) {
        return Err(Error::Integrity);
    }
    let mut ctr = inc32(&j);
    ctr32(aes, &mut ctr, data);
    Ok(())
}

/// GMAC: the GCM tag of `aad` without data.
pub fn gmac(aes: &Aes, iv: &[u8], aad: &[u8]) -> Result<[u8; 16]> {
    gcm_encrypt(aes, iv, aad, &mut [])
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use super::{Aes, ctr32};
use crate::ct;
use crate::{Error, Result};

struct CbcMac<'a> {
    aes: &'a Aes,
    state: [u8; 16],
    len: usize,
}

impl CbcMac<'_> {
    fn absorb(&mut self, mut data: &[u8]) {
        while !data.is_empty() {
            let n = (16 - self.len).min(data.len());
            for (s, d) in self.state[self.len..self.len + n].iter_mut().zip(data) {
                *s ^= d;
            }
            self.len += n;
            data = &data[n..];
            if self.len == 16 {
                self.aes.encrypt_block(&mut self.state);
                self.len = 0;
            }
        }
    }

    fn pad(&mut self) {
        if self.len > 0 {
            self.aes.encrypt_block(&mut self.state);
            self.len = 0;
        }
    }
}

fn check(nonce: &[u8], data_len: usize, tag_len: usize) -> Result<usize> {
    let l = 15usize.wrapping_sub(nonce.len());
    let fits = l >= 8 || (data_len as u64) < 1 << (8 * l);
    if !(2..=8).contains(&l) || !(4..=16).contains(&tag_len) || !tag_len.is_multiple_of(2) || !fits {
        return Err(Error::InvalidLength);
    }
    Ok(l)
}

fn mac(aes: &Aes, nonce: &[u8], l: usize, aad: &[u8], plain: &[u8], tag_len: usize) -> [u8; 16] {
    let mut b0 = [0u8; 16];
    b0[0] = (if aad.is_empty() { 0 } else { 0x40 }) | (((tag_len - 2) / 2) << 3) as u8 | (l - 1) as u8;
    b0[1..1 + nonce.len()].copy_from_slice(nonce);
    let len = (plain.len() as u64).to_be_bytes();
    b0[16 - l..].copy_from_slice(&len[8 - l..]);
    let mut state = b0;
    aes.encrypt_block(&mut state);
    let mut mac = CbcMac { aes, state, len: 0 };
    if !aad.is_empty() {
        if aad.len() < 0xff00 {
            mac.absorb(&(aad.len() as u16).to_be_bytes());
        } else {
            mac.absorb(&[0xff, 0xfe]);
            mac.absorb(&(aad.len() as u32).to_be_bytes());
        }
        mac.absorb(aad);
        mac.pad();
    }
    mac.absorb(plain);
    mac.pad();
    mac.state
}

fn counter(nonce: &[u8], l: usize) -> [u8; 16] {
    let mut a = [0u8; 16];
    a[0] = (l - 1) as u8;
    a[1..1 + nonce.len()].copy_from_slice(nonce);
    a
}

/// CCM in place: a nonce of 7 to 13 bytes (15 − L), and a tag of `tag.len()` bytes, even, 4 to 16.
pub fn ccm_encrypt(aes: &Aes, nonce: &[u8], aad: &[u8], data: &mut [u8], tag: &mut [u8]) -> Result<()> {
    let l = check(nonce, data.len(), tag.len())?;
    let t = mac(aes, nonce, l, aad, data, tag.len());
    let mut ctr = counter(nonce, l);
    let mut s0 = ctr;
    aes.encrypt_block(&mut s0);
    for ((out, t), s) in tag.iter_mut().zip(t).zip(s0) {
        *out = t ^ s;
    }
    ctr[15] = 1;
    ctr32(aes, &mut ctr, data);
    Ok(())
}

/// Decrypts in place if `tag` checks; else fails with `Integrity` and clears `data`.
pub fn ccm_decrypt(aes: &Aes, nonce: &[u8], aad: &[u8], data: &mut [u8], tag: &[u8]) -> Result<()> {
    let l = check(nonce, data.len(), tag.len())?;
    let mut ctr = counter(nonce, l);
    let mut s0 = ctr;
    aes.encrypt_block(&mut s0);
    ctr[15] = 1;
    ctr32(aes, &mut ctr, data);
    let mut t = mac(aes, nonce, l, aad, data, tag.len());
    for (t, s) in t.iter_mut().zip(s0) {
        *t ^= s;
    }
    if !ct::eq(&t[..tag.len()], tag) {
        ct::zeroize(data);
        return Err(Error::Integrity);
    }
    Ok(())
}

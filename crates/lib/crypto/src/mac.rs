/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use crate::aes::Aes;
use crate::ct;
use crate::hash::Hash;

#[derive(Clone)]
pub struct Hmac<H: Hash> {
    inner: H,
    outer: H,
}

impl<H: Hash> Hmac<H> {
    pub fn new(key: &[u8]) -> Self {
        let mut block = [0u8; 128];
        let block = &mut block[..H::BLOCK];
        if key.len() > H::BLOCK {
            let digest = H::digest(key);
            block[..H::OUTPUT].copy_from_slice(digest.as_ref());
        } else {
            block[..key.len()].copy_from_slice(key);
        }
        let mut inner = H::new();
        let mut outer = H::new();
        for byte in block.iter_mut() {
            *byte ^= 0x36;
        }
        inner.update(block);
        for byte in block.iter_mut() {
            *byte ^= 0x36 ^ 0x5c;
        }
        outer.update(block);
        ct::zeroize(block);
        Self { inner, outer }
    }

    pub fn update(&mut self, data: &[u8]) {
        self.inner.update(data);
    }

    pub fn finalize(self) -> H::Output {
        let mut outer = self.outer;
        outer.update(self.inner.finalize().as_ref());
        outer.finalize()
    }

    /// Compares in constant time; `tag` may be a truncation of the full output.
    pub fn verify(self, tag: &[u8]) -> bool {
        let full = self.finalize();
        !tag.is_empty() && tag.len() <= H::OUTPUT && ct::eq(&full.as_ref()[..tag.len()], tag)
    }

    pub fn mac(key: &[u8], data: &[u8]) -> H::Output {
        let mut mac = Self::new(key);
        mac.update(data);
        mac.finalize()
    }
}

/// AES-CMAC (OMAC1) with a key of any AES size.
#[derive(Clone)]
pub struct Cmac {
    aes: Aes,
    state: [u8; 16],
    buf: [u8; 16],
    len: usize,
}

fn dbl(block: &[u8; 16]) -> [u8; 16] {
    let mut out = [0u8; 16];
    for i in 0..16 {
        out[i] = block[i] << 1 | if i < 15 { block[i + 1] >> 7 } else { 0 };
    }
    out[15] ^= 0x87 & (block[0] >> 7).wrapping_neg();
    out
}

impl Cmac {
    pub fn new(aes: Aes) -> Self {
        Self { aes, state: [0; 16], buf: [0; 16], len: 0 }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        while !data.is_empty() {
            if self.len == 16 {
                for (s, b) in self.state.iter_mut().zip(&self.buf) {
                    *s ^= b;
                }
                self.aes.encrypt_block(&mut self.state);
                self.len = 0;
            }
            let n = (16 - self.len).min(data.len());
            self.buf[self.len..self.len + n].copy_from_slice(&data[..n]);
            self.len += n;
            data = &data[n..];
        }
    }

    pub fn finalize(mut self) -> [u8; 16] {
        let mut l = [0u8; 16];
        self.aes.encrypt_block(&mut l);
        let k1 = dbl(&l);
        let key = if self.len == 16 {
            k1
        } else {
            self.buf[self.len] = 0x80;
            self.buf[self.len + 1..].fill(0);
            dbl(&k1)
        };
        for ((s, b), k) in self.state.iter_mut().zip(&self.buf).zip(&key) {
            *s ^= b ^ k;
        }
        self.aes.encrypt_block(&mut self.state);
        self.state
    }

    /// Compares in constant time; `tag` may be a truncation of the full output.
    pub fn verify(self, tag: &[u8]) -> bool {
        let full = self.finalize();
        !tag.is_empty() && tag.len() <= 16 && ct::eq(&full[..tag.len()], tag)
    }

    pub fn mac(aes: &Aes, data: &[u8]) -> [u8; 16] {
        let mut mac = Self::new(aes.clone());
        mac.update(data);
        mac.finalize()
    }
}

/// SipHash-2-4.
pub fn siphash(k0: u64, k1: u64, data: &[u8]) -> u64 {
    let mut v = [k0 ^ 0x736f6d6570736575, k1 ^ 0x646f72616e646f6d, k0 ^ 0x6c7967656e657261, k1 ^ 0x7465646279746573];
    let round = |v: &mut [u64; 4]| {
        v[0] = v[0].wrapping_add(v[1]);
        v[1] = v[1].rotate_left(13) ^ v[0];
        v[0] = v[0].rotate_left(32);
        v[2] = v[2].wrapping_add(v[3]);
        v[3] = v[3].rotate_left(16) ^ v[2];
        v[0] = v[0].wrapping_add(v[3]);
        v[3] = v[3].rotate_left(21) ^ v[0];
        v[2] = v[2].wrapping_add(v[1]);
        v[1] = v[1].rotate_left(17) ^ v[2];
        v[2] = v[2].rotate_left(32);
    };
    let mut chunks = data.chunks_exact(8);
    for chunk in &mut chunks {
        let m = u64::from_le_bytes(chunk.try_into().unwrap());
        v[3] ^= m;
        round(&mut v);
        round(&mut v);
        v[0] ^= m;
    }
    let mut last = [0u8; 8];
    last[..chunks.remainder().len()].copy_from_slice(chunks.remainder());
    last[7] = data.len() as u8;
    let m = u64::from_le_bytes(last);
    v[3] ^= m;
    round(&mut v);
    round(&mut v);
    v[0] ^= m;
    v[2] ^= 0xff;
    for _ in 0..4 {
        round(&mut v);
    }
    v[0] ^ v[1] ^ v[2] ^ v[3]
}

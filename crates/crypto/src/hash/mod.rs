/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

mod md5;
mod sha1;
mod sha256;

use core::fmt;

pub use md5::Md5;
pub use sha1::Sha1;
pub use sha256::Sha256;

pub trait Hash: Clone {
    const OUTPUT: usize;
    const BLOCK: usize;
    type Output: Copy + Eq + fmt::Debug + AsRef<[u8]> + AsMut<[u8]>;
    const ZERO: Self::Output;

    fn new() -> Self;
    fn update(&mut self, data: &[u8]);
    fn finalize(self) -> Self::Output;

    fn digest(data: &[u8]) -> Self::Output {
        let mut hash = Self::new();
        hash.update(data);
        hash.finalize()
    }
}

/// The 64-byte blocks of the MD4 family, with their padding.
#[derive(Clone)]
struct Blocks {
    buf: [u8; 64],
    len: usize,
    total: u64,
}

impl Blocks {
    const fn new() -> Self {
        Self { buf: [0; 64], len: 0, total: 0 }
    }

    fn update(&mut self, mut data: &[u8], mut compress: impl FnMut(&[u8; 64])) {
        self.total = self.total.wrapping_add(data.len() as u64);
        if self.len > 0 {
            let n = (64 - self.len).min(data.len());
            self.buf[self.len..self.len + n].copy_from_slice(&data[..n]);
            self.len += n;
            data = &data[n..];
            if self.len < 64 {
                return;
            }
            compress(&self.buf);
            self.len = 0;
        }
        let (blocks, rest) = data.as_chunks::<64>();
        for block in blocks {
            compress(block);
        }
        self.buf[..rest.len()].copy_from_slice(rest);
        self.len = rest.len();
    }

    fn finish(&mut self, big_endian: bool, mut compress: impl FnMut(&[u8; 64])) {
        let bits = self.total.wrapping_mul(8);
        self.buf[self.len] = 0x80;
        self.buf[self.len + 1..].fill(0);
        if self.len >= 56 {
            compress(&self.buf);
            self.buf.fill(0);
        }
        self.buf[56..].copy_from_slice(&if big_endian { bits.to_be_bytes() } else { bits.to_le_bytes() });
        compress(&self.buf);
    }
}

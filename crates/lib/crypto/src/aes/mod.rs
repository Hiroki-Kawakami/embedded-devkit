/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

mod ccm;
mod gcm;
mod wrap;

pub use ccm::{ccm_decrypt, ccm_encrypt};
pub use gcm::{gcm_decrypt, gcm_encrypt, gmac};
pub use wrap::{unwrap, wrap};

use crate::ct;
use crate::{Error, Result};

const fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut r = 0;
    while b != 0 {
        if b & 1 != 0 {
            r ^= a;
        }
        a = (a << 1) ^ if a & 0x80 != 0 { 0x1b } else { 0 };
        b >>= 1;
    }
    r
}

const fn sboxes() -> ([u8; 256], [u8; 256]) {
    let mut sbox = [0u8; 256];
    let mut inv = [0u8; 256];
    let mut x = 0;
    while x < 256 {
        let mut y: u8 = 1;
        let mut i = 0;
        while i < 254 {
            y = gf_mul(y, x as u8);
            i += 1;
        }
        if x == 0 {
            y = 0;
        }
        let s = y ^ y.rotate_left(1) ^ y.rotate_left(2) ^ y.rotate_left(3) ^ y.rotate_left(4) ^ 0x63;
        sbox[x] = s;
        inv[s as usize] = x as u8;
        x += 1;
    }
    (sbox, inv)
}

// Indexed by secret bytes: not constant time where a data cache can be probed.
// Hardware AES takes over where that matters.
pub const SBOX: [u8; 256] = sboxes().0;
const INV_SBOX: [u8; 256] = sboxes().1;

fn xtime(a: u8) -> u8 {
    (a << 1) ^ (0x1b & (a >> 7).wrapping_neg())
}

/// An AES key of 128, 192 or 256 bits, expanded.
#[derive(Clone)]
pub struct Aes {
    round_keys: [u8; 240],
    rounds: usize,
}

impl Aes {
    pub fn new(key: &[u8]) -> Result<Self> {
        let nk = match key.len() {
            16 | 24 | 32 => key.len() / 4,
            _ => return Err(Error::InvalidLength),
        };
        let rounds = nk + 6;
        let mut w = [0u8; 240];
        w[..key.len()].copy_from_slice(key);
        let mut rcon = 1u8;
        for i in nk..4 * (rounds + 1) {
            let mut t: [u8; 4] = w[4 * (i - 1)..4 * i].try_into().unwrap();
            if i % nk == 0 {
                t = [SBOX[t[1] as usize] ^ rcon, SBOX[t[2] as usize], SBOX[t[3] as usize], SBOX[t[0] as usize]];
                rcon = xtime(rcon);
            } else if nk > 6 && i % nk == 4 {
                t = t.map(|b| SBOX[b as usize]);
            }
            for j in 0..4 {
                w[4 * i + j] = w[4 * (i - nk) + j] ^ t[j];
            }
        }
        Ok(Self { round_keys: w, rounds })
    }

    pub fn new_128(key: &[u8; 16]) -> Self {
        Self::new(key).unwrap()
    }

    fn add_round_key(&self, state: &mut [u8; 16], round: usize) {
        for (s, k) in state.iter_mut().zip(&self.round_keys[16 * round..16 * round + 16]) {
            *s ^= k;
        }
    }

    pub fn encrypt_block(&self, block: &mut [u8; 16]) {
        self.add_round_key(block, 0);
        for round in 1..=self.rounds {
            let s = block.map(|b| SBOX[b as usize]);
            for c in 0..4 {
                for r in 0..4 {
                    block[r + 4 * c] = s[r + 4 * ((c + r) % 4)];
                }
            }
            if round != self.rounds {
                for col in block.as_chunks_mut::<4>().0 {
                    let [a0, a1, a2, a3] = [col[0], col[1], col[2], col[3]];
                    let all = a0 ^ a1 ^ a2 ^ a3;
                    col[0] ^= all ^ xtime(a0 ^ a1);
                    col[1] ^= all ^ xtime(a1 ^ a2);
                    col[2] ^= all ^ xtime(a2 ^ a3);
                    col[3] ^= all ^ xtime(a3 ^ a0);
                }
            }
            self.add_round_key(block, round);
        }
    }

    pub fn decrypt_block(&self, block: &mut [u8; 16]) {
        self.add_round_key(block, self.rounds);
        for round in (0..self.rounds).rev() {
            let s = *block;
            for c in 0..4 {
                for r in 0..4 {
                    block[r + 4 * c] = INV_SBOX[s[r + 4 * ((c + 4 - r) % 4)] as usize];
                }
            }
            self.add_round_key(block, round);
            if round != 0 {
                for col in block.as_chunks_mut::<4>().0 {
                    let u = xtime(xtime(col[0] ^ col[2]));
                    let v = xtime(xtime(col[1] ^ col[3]));
                    col[0] ^= u;
                    col[1] ^= v;
                    col[2] ^= u;
                    col[3] ^= v;
                    let [a0, a1, a2, a3] = [col[0], col[1], col[2], col[3]];
                    let all = a0 ^ a1 ^ a2 ^ a3;
                    col[0] ^= all ^ xtime(a0 ^ a1);
                    col[1] ^= all ^ xtime(a1 ^ a2);
                    col[2] ^= all ^ xtime(a2 ^ a3);
                    col[3] ^= all ^ xtime(a3 ^ a0);
                }
            }
        }
    }
}

impl Drop for Aes {
    fn drop(&mut self) {
        ct::zeroize(&mut self.round_keys);
    }
}

/// CBC in place; `data` is a whole number of blocks.
pub fn cbc_encrypt(aes: &Aes, iv: &[u8; 16], data: &mut [u8]) -> Result<()> {
    if !data.len().is_multiple_of(16) {
        return Err(Error::InvalidLength);
    }
    let mut prev = *iv;
    for block in data.as_chunks_mut::<16>().0 {
        for (p, b) in prev.iter_mut().zip(block.iter()) {
            *p ^= b;
        }
        aes.encrypt_block(&mut prev);
        *block = prev;
    }
    Ok(())
}

/// CBC in place; `data` is a whole number of blocks.
pub fn cbc_decrypt(aes: &Aes, iv: &[u8; 16], data: &mut [u8]) -> Result<()> {
    if !data.len().is_multiple_of(16) {
        return Err(Error::InvalidLength);
    }
    let mut prev = *iv;
    for block in data.as_chunks_mut::<16>().0 {
        let cipher = *block;
        let mut plain = cipher;
        aes.decrypt_block(&mut plain);
        for ((b, p), v) in block.iter_mut().zip(plain).zip(prev) {
            *b = p ^ v;
        }
        prev = cipher;
    }
    Ok(())
}

/// Counter mode on the low 32 bits of `counter`, big-endian, as CCM and GCM use it.
fn ctr32(aes: &Aes, counter: &mut [u8; 16], data: &mut [u8]) {
    for chunk in data.chunks_mut(16) {
        let mut stream = *counter;
        aes.encrypt_block(&mut stream);
        for (d, s) in chunk.iter_mut().zip(stream) {
            *d ^= s;
        }
        let n = u32::from_be_bytes(counter[12..].try_into().unwrap()).wrapping_add(1);
        counter[12..].copy_from_slice(&n.to_be_bytes());
    }
}

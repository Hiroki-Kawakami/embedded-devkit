/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The PRF and KDF of IEEE 802.11.
 */

use devkit_crypto::hash::{Sha1, Sha256};
use devkit_crypto::mac::Hmac;

/// PRF-n with HMAC-SHA1, n being the length of `out`.
pub(crate) fn prf_sha1(key: &[u8], label: &[u8], data: &[&[u8]], out: &mut [u8]) {
    for (i, chunk) in out.chunks_mut(20).enumerate() {
        let mut mac = Hmac::<Sha1>::new(key);
        mac.update(label);
        mac.update(&[0]);
        for part in data {
            mac.update(part);
        }
        mac.update(&[i as u8]);
        chunk.copy_from_slice(&mac.finalize()[..chunk.len()]);
    }
}

/// KDF-SHA256-n, n being the length of `out` in bits.
pub(crate) fn kdf_sha256(key: &[u8], label: &[u8], context: &[&[u8]], out: &mut [u8]) {
    let bits = (out.len() * 8) as u16;
    for (i, chunk) in out.chunks_mut(32).enumerate() {
        let mut mac = Hmac::<Sha256>::new(key);
        mac.update(&(i as u16 + 1).to_le_bytes());
        mac.update(label);
        for part in context {
            mac.update(part);
        }
        mac.update(&bits.to_le_bytes());
        chunk.copy_from_slice(&mac.finalize()[..chunk.len()]);
    }
}

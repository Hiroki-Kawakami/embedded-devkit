/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use crate::hash::Hash;
use crate::mac::Hmac;
use crate::{Error, Result};

pub fn pbkdf2_hmac<H: Hash>(password: &[u8], salt: &[u8], iterations: u32, out: &mut [u8]) {
    let prf = Hmac::<H>::new(password);
    for (i, chunk) in out.chunks_mut(H::OUTPUT).enumerate() {
        let mut mac = prf.clone();
        mac.update(salt);
        mac.update(&(i as u32 + 1).to_be_bytes());
        let mut u = mac.finalize();
        let mut t = u;
        for _ in 1..iterations {
            let mut mac = prf.clone();
            mac.update(u.as_ref());
            u = mac.finalize();
            for (t, u) in t.as_mut().iter_mut().zip(u.as_ref()) {
                *t ^= u;
            }
        }
        chunk.copy_from_slice(&t.as_ref()[..chunk.len()]);
    }
}

pub fn pbkdf2_hmac_sha1(password: &[u8], salt: &[u8], iterations: u32, out: &mut [u8]) {
    pbkdf2_hmac::<crate::hash::Sha1>(password, salt, iterations, out)
}

#[derive(Clone)]
pub struct Hkdf<H: Hash> {
    prk: Hmac<H>,
}

impl<H: Hash> Hkdf<H> {
    pub fn new(salt: &[u8], ikm: &[u8]) -> Self {
        Self::from_prk(Self::extract(salt, ikm).as_ref())
    }

    pub fn extract(salt: &[u8], ikm: &[u8]) -> H::Output {
        Hmac::<H>::mac(salt, ikm)
    }

    pub fn from_prk(prk: &[u8]) -> Self {
        Self { prk: Hmac::new(prk) }
    }

    /// `info` is the concatenation of its parts. At most 255 hash lengths.
    pub fn expand(&self, info: &[&[u8]], out: &mut [u8]) -> Result<()> {
        if out.len() > 255 * H::OUTPUT {
            return Err(Error::InvalidLength);
        }
        let mut previous = H::ZERO;
        for (i, chunk) in out.chunks_mut(H::OUTPUT).enumerate() {
            let mut mac = self.prk.clone();
            if i > 0 {
                mac.update(previous.as_ref());
            }
            for part in info {
                mac.update(part);
            }
            mac.update(&[i as u8 + 1]);
            previous = mac.finalize();
            chunk.copy_from_slice(&previous.as_ref()[..chunk.len()]);
        }
        Ok(())
    }
}

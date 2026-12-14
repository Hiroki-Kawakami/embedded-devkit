/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Station-side key management of WPA personal, without I/O: what to send and which keys to install.
 */

#![cfg_attr(not(test), no_std)]

extern crate alloc;

pub mod ccmp;
mod handshake;
mod ie;
mod prf;
mod sae;
#[cfg(test)]
mod tests;

use devkit_crypto::hash::Sha1;
use devkit_crypto::kdf::pbkdf2_hmac;

pub use handshake::{Action, Handshake};
pub use ie::{Akm, Cipher, MgmtCipher, Network, Offer, Proto, parse, select};
pub use sae::{Sae, SaeCommit};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    /// The AP offers nothing that this crate implements.
    Unsupported,
    /// Malformed, or of a kind that is not expected from an AP.
    Invalid,
    /// The MIC does not check: the frame is to be dropped.
    Mic,
    /// The replay counter did not increase.
    Replay,
    /// The AP's element in message 3 differs from that of its beacon or probe response.
    Mismatch,
    /// A frame that does not fit the state of the handshake.
    Unexpected,
    /// SAE failed: a rejection, an invalid peer commit or confirm.
    Sae,
}

/// The PMK of a passphrase (8 to 63 bytes, PBKDF2-SHA1 with 4096 iterations) or of 64 hex digits.
pub fn psk(password: &[u8], ssid: &[u8]) -> Result<[u8; 32], Error> {
    let mut pmk = [0u8; 32];
    if password.len() == 64 {
        for (byte, pair) in pmk.iter_mut().zip(password.as_chunks::<2>().0) {
            let digits = core::str::from_utf8(pair).map_err(|_| Error::Invalid)?;
            *byte = u8::from_str_radix(digits, 16).map_err(|_| Error::Invalid)?;
        }
        return Ok(pmk);
    }
    if !(8..=63).contains(&password.len()) || ssid.len() > 32 {
        return Err(Error::Invalid);
    }
    pbkdf2_hmac::<Sha1>(password, ssid, 4096, &mut pmk);
    Ok(pmk)
}

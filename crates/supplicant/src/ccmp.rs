/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * CCMP-128 protection of whole 802.11 frames, in software.
 */

use alloc::vec::Vec;

use devkit_crypto::aes::{self, Aes};

const FC_TO_FROM_DS: u16 = 0x0300;
const FC_RETRY: u16 = 0x0800;
const FC_POWER: u16 = 0x1000;
const FC_MORE_DATA: u16 = 0x2000;
const FC_PROTECTED: u16 = 0x4000;
const FC_ORDER: u16 = 0x8000;

fn aad_nonce(header: &[u8], pn: &[u8; 6]) -> (Vec<u8>, [u8; 13]) {
    let mut fc = u16::from_le_bytes([header[0], header[1]]);
    let kind = (fc >> 2) & 3;
    let addr4 = fc & FC_TO_FROM_DS == FC_TO_FROM_DS;
    let qos = kind == 2 && fc & 0x0080 != 0;
    let mut nonce = [0u8; 13];
    if kind == 2 {
        fc &= !0x0070;
        if qos {
            fc &= !FC_ORDER;
        }
    } else if kind == 0 {
        nonce[0] = 0x10;
    }
    fc &= !(FC_RETRY | FC_POWER | FC_MORE_DATA);
    fc |= FC_PROTECTED;
    let mut aad = Vec::with_capacity(30);
    aad.extend_from_slice(&fc.to_le_bytes());
    aad.extend_from_slice(&header[4..22]);
    aad.extend_from_slice(&(u16::from_le_bytes([header[22], header[23]]) & 0x000f).to_le_bytes());
    let mut qc = 24;
    if addr4 {
        aad.extend_from_slice(&header[24..30]);
        qc = 30;
    }
    if qos {
        let tid = header[qc] & 0x0f;
        aad.extend_from_slice(&[tid, 0]);
        nonce[0] = tid;
    }
    nonce[1..7].copy_from_slice(&header[10..16]);
    nonce[7..].copy_from_slice(pn);
    (aad, nonce)
}

fn header_ok(frame: &[u8], header_len: usize) -> bool {
    if header_len < 24 || header_len > frame.len() {
        return false;
    }
    let fc = u16::from_le_bytes([frame[0], frame[1]]);
    let qos = (fc >> 2) & 3 == 2 && fc & 0x0080 != 0;
    let needed = 24 + if fc & FC_TO_FROM_DS == FC_TO_FROM_DS { 6 } else { 0 } + if qos { 2 } else { 0 };
    header_len >= needed
}

/// `frame` is a whole MPDU of `header_len` bytes of header and the plaintext; `pn` is PN5
/// first, PN0 last. Returns it with the Protected bit set, the CCMP header and the MIC.
/// Panics unless the header is at least as long as its frame control field asks for.
pub fn encrypt(tk: &[u8; 16], frame: &[u8], header_len: usize, pn: [u8; 6], key_id: u8) -> Vec<u8> {
    assert!(header_ok(frame, header_len));
    let mut out = Vec::with_capacity(frame.len() + 16);
    out.extend_from_slice(&frame[..header_len]);
    let fc = u16::from_le_bytes([out[0], out[1]]) | FC_PROTECTED;
    out[..2].copy_from_slice(&fc.to_le_bytes());
    out.extend_from_slice(&[pn[5], pn[4], 0, 0x20 | (key_id << 6), pn[3], pn[2], pn[1], pn[0]]);
    let (aad, nonce) = aad_nonce(&out[..header_len], &pn);
    let start = out.len();
    out.extend_from_slice(&frame[header_len..]);
    let mut mic = [0u8; 8];
    aes::ccm_encrypt(&Aes::new_128(tk), &nonce, &aad, &mut out[start..], &mut mic).unwrap();
    out.extend_from_slice(&mic);
    out
}

/// The PN in the CCMP header that follows `header_len` bytes of header, PN5 first.
pub fn pn(frame: &[u8], header_len: usize) -> Option<[u8; 6]> {
    let h = frame.get(header_len..header_len + 8)?;
    Some([h[7], h[6], h[5], h[4], h[1], h[0]])
}

/// The plaintext frame, without the CCMP header and MIC and with the Protected bit cleared,
/// if the MIC checks. The caller checks the PN for replays, with [`pn`].
pub fn decrypt(tk: &[u8; 16], frame: &[u8], header_len: usize) -> Option<Vec<u8>> {
    if !header_ok(frame, header_len) || frame.len() < header_len + 16 || frame[header_len + 3] & 0x20 == 0 {
        return None;
    }
    let pn = pn(frame, header_len)?;
    let (aad, nonce) = aad_nonce(&frame[..header_len], &pn);
    let mut out = Vec::with_capacity(frame.len() - 16);
    out.extend_from_slice(&frame[..header_len]);
    out.extend_from_slice(&frame[header_len + 8..frame.len() - 8]);
    let tag = &frame[frame.len() - 8..];
    aes::ccm_decrypt(&Aes::new_128(tk), &nonce, &aad, &mut out[header_len..], tag).ok()?;
    let fc = u16::from_le_bytes([out[0], out[1]]) & !FC_PROTECTED;
    out[..2].copy_from_slice(&fc.to_le_bytes());
    Some(out)
}

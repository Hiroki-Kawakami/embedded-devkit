/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * TKIP of whole unfragmented MPDUs: Michael, the key mixing and WEP, as
 * IEEE 802.11 specifies.
 */

use alloc::vec::Vec;

use devkit_crypto::aes::SBOX;
use devkit_crypto::crc32::crc32;
use devkit_crypto::rc4::Rc4;

use crate::frame;

const IV_LEN: usize = 8;
const MIC_LEN: usize = 8;
const ICV_LEN: usize = 4;

const fn tkip_sbox() -> [u16; 256] {
    let mut table = [0u16; 256];
    let mut i = 0;
    while i < 256 {
        let s = SBOX[i];
        let double = (s << 1) ^ if s & 0x80 != 0 { 0x1b } else { 0 };
        table[i] = (double as u16) << 8 | (double ^ s) as u16;
        i += 1;
    }
    table
}

const S: [u16; 256] = tkip_sbox();

fn s(v: u16) -> u16 {
    S[usize::from(v as u8)] ^ S[usize::from(v >> 8)].rotate_left(8)
}

fn mk16(key: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([key[i], key[i + 1]])
}

fn phase1(tk: &[u8], ta: &[u8; 6], iv32: u32) -> [u16; 5] {
    let mut p = [iv32 as u16, (iv32 >> 16) as u16, mk16(ta, 0), mk16(ta, 2), mk16(ta, 4)];
    for i in 0..8u16 {
        let j = 2 * usize::from(i & 1);
        p[0] = p[0].wrapping_add(s(p[4] ^ mk16(tk, j)));
        p[1] = p[1].wrapping_add(s(p[0] ^ mk16(tk, 4 + j)));
        p[2] = p[2].wrapping_add(s(p[1] ^ mk16(tk, 8 + j)));
        p[3] = p[3].wrapping_add(s(p[2] ^ mk16(tk, 12 + j)));
        p[4] = p[4].wrapping_add(s(p[3] ^ mk16(tk, j))).wrapping_add(i);
    }
    p
}

fn phase2(tk: &[u8], ttak: &[u16; 5], iv16: u16) -> [u8; 16] {
    let mut p = [ttak[0], ttak[1], ttak[2], ttak[3], ttak[4], ttak[4].wrapping_add(iv16)];
    for i in 0..6 {
        p[i] = p[i].wrapping_add(s(p[(i + 5) % 6] ^ mk16(tk, 2 * i)));
    }
    p[0] = p[0].wrapping_add((p[5] ^ mk16(tk, 12)).rotate_right(1));
    p[1] = p[1].wrapping_add((p[0] ^ mk16(tk, 14)).rotate_right(1));
    for i in 2..6 {
        p[i] = p[i].wrapping_add(p[i - 1].rotate_right(1));
    }
    let mut seed = [0u8; 16];
    seed[0] = (iv16 >> 8) as u8;
    seed[1] = (seed[0] | 0x20) & 0x7f;
    seed[2] = iv16 as u8;
    seed[3] = ((p[5] ^ mk16(tk, 0)) >> 1) as u8;
    for (i, v) in p.iter().enumerate() {
        seed[4 + 2 * i..6 + 2 * i].copy_from_slice(&v.to_le_bytes());
    }
    seed
}

pub fn michael(key: &[u8], message: &[u8]) -> [u8; 8] {
    let mut l = u32::from_le_bytes([key[0], key[1], key[2], key[3]]);
    let mut r = u32::from_le_bytes([key[4], key[5], key[6], key[7]]);
    let mut block = |w: u32| {
        l ^= w;
        r ^= l.rotate_left(17);
        l = l.wrapping_add(r);
        r ^= (l & 0xff00_ff00) >> 8 | (l & 0x00ff_00ff) << 8;
        l = l.wrapping_add(r);
        r ^= l.rotate_left(3);
        l = l.wrapping_add(r);
        r ^= l.rotate_right(2);
        l = l.wrapping_add(r);
    };
    let mut tail = Vec::with_capacity(message.len() + 8);
    tail.extend_from_slice(message);
    tail.push(0x5a);
    tail.extend_from_slice(&[0; 4]);
    while tail.len() % 4 != 0 {
        tail.push(0);
    }
    for word in tail.chunks_exact(4) {
        block(u32::from_le_bytes([word[0], word[1], word[2], word[3]]));
    }
    let mut mic = [0u8; 8];
    mic[..4].copy_from_slice(&l.to_le_bytes());
    mic[4..].copy_from_slice(&r.to_le_bytes());
    mic
}

fn msdu_mic(key: &[u8], destination: [u8; 6], source: [u8; 6], priority: u8, data: &[u8]) -> [u8; 8] {
    let mut message = Vec::with_capacity(16 + data.len());
    message.extend_from_slice(&destination);
    message.extend_from_slice(&source);
    message.extend_from_slice(&[priority, 0, 0, 0]);
    message.extend_from_slice(data);
    michael(key, &message)
}

fn priority(frame: &[u8], header_len: usize) -> u8 {
    if frame::kind(frame) & 0x80 != 0 { frame[header_len - 2] & 0x0f } else { 0 }
}

fn rc4_key(tk: &[u8], ta: &[u8; 6], pn: [u8; 6]) -> [u8; 16] {
    let iv32 = u32::from_be_bytes([pn[0], pn[1], pn[2], pn[3]]);
    let iv16 = u16::from_be_bytes([pn[4], pn[5]]);
    phase2(tk, &phase1(tk, ta, iv32), iv16)
}

/// To the AP: the MSDU's MIC with the key of frames to it. `pn` is the TSC,
/// TSC5 first.
pub fn encrypt(key: &[u8], frame: &[u8], header_len: usize, pn: [u8; 6]) -> Vec<u8> {
    let (Some(ta), Some(destination)) = (frame::addr(frame, 1), frame::addr(frame, 2)) else { return frame.to_vec() };
    let tk = &key[..16];
    let mic = msdu_mic(&key[24..32], destination, ta, priority(frame, header_len), &frame[header_len..]);
    let seed = rc4_key(tk, &ta, pn);
    let mut out = Vec::with_capacity(frame.len() + IV_LEN + MIC_LEN + ICV_LEN);
    out.extend_from_slice(&frame[..header_len]);
    out[1] |= frame::PROTECTED;
    out.extend_from_slice(&[seed[0], seed[1], seed[2], 0x20, pn[3], pn[2], pn[1], pn[0]]);
    let start = out.len();
    out.extend_from_slice(&frame[header_len..]);
    out.extend_from_slice(&mic);
    let icv = crc32(&out[start..]);
    out.extend_from_slice(&icv.to_le_bytes());
    Rc4::new(&seed).apply(&mut out[start..]);
    out
}

/// From the AP: the plaintext frame without the IV, MIC and ICV, with the
/// Protected bit cleared, and its TSC, TSC5 first.
pub fn decrypt(key: &[u8], frame: &[u8], header_len: usize, _pairwise: bool) -> Option<(Vec<u8>, [u8; 6])> {
    if key.len() < 32 || frame.len() < header_len + IV_LEN + MIC_LEN + ICV_LEN {
        return None;
    }
    let iv = &frame[header_len..header_len + IV_LEN];
    if iv[3] & 0x20 == 0 {
        return None;
    }
    let pn = [iv[7], iv[6], iv[5], iv[4], iv[0], iv[2]];
    let ta = frame::addr(frame, 1)?;
    let seed = rc4_key(&key[..16], &ta, pn);
    let mut body = frame[header_len + IV_LEN..].to_vec();
    Rc4::new(&seed).apply(&mut body);
    let (data, icv) = body.split_at(body.len() - ICV_LEN);
    if crc32(data).to_le_bytes() != icv {
        return None;
    }
    let (msdu, mic) = data.split_at(data.len() - MIC_LEN);
    let destination = frame::addr(frame, 0)?;
    let source = if frame::flags(frame) & frame::FROM_DS != 0 { frame::addr(frame, 2)? } else { ta };
    let expected = msdu_mic(&key[16..24], destination, source, priority(frame, header_len), msdu);
    if !devkit_crypto::ct::eq(&expected, mic) {
        devkit::warn!("TKIP: Michael MIC failure");
        return None;
    }
    let mut out = Vec::with_capacity(header_len + msdu.len());
    out.extend_from_slice(&frame[..header_len]);
    out[1] &= !frame::PROTECTED;
    out.extend_from_slice(msdu);
    Some((out, pn))
}

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The layout of blocks and records. See docs/format.md.
 */

use alloc::vec::Vec;

pub const MAGIC: [u8; 4] = *b"DKNV";
pub const VERSION: u8 = 1;
pub const HEADER_SIZE: usize = 32;
pub const RECORD_HEADER: usize = 12;
pub const MAX_NAME: usize = 32;

pub const ERASED: u8 = 0xff;
pub const WRITTEN: u8 = 0xfe;
pub const VALID: u8 = 0xfc;
pub const REPLACED: u8 = 0xf8;

pub const KIND_DIRECTORY: u8 = 1;
pub const KIND_DATA: u8 = 2;

pub const RANGES: u8 = 0x80;
pub const NAMESPACE: u8 = 0x81;
pub const COMMIT: u8 = 0x82;
pub const END: u8 = 0x83;

const CRC_TABLE: [u32; 256] = {
    let mut table = [0; 256];
    let mut i = 0;
    while i < 256 {
        let mut crc = i as u32;
        let mut bit = 0;
        while bit < 8 {
            crc = crc >> 1 ^ (0xedb8_8320 & (crc & 1).wrapping_neg());
            bit += 1;
        }
        table[i] = crc;
        i += 1;
    }
    table
};

/// CRC-32 as zlib's.
pub fn crc32(parts: &[&[u8]]) -> u32 {
    let mut crc = !0u32;
    for part in parts {
        for &byte in *part {
            crc = crc >> 8 ^ CRC_TABLE[((crc ^ byte as u32) & 0xff) as usize];
        }
    }
    !crc
}

/// FNV-1a of the namespace's number and the key.
pub fn hash(namespace: u8, key: &[u8]) -> u32 {
    let mut hash = 0x811c_9dc5u32;
    for &byte in core::iter::once(&namespace).chain(key) {
        hash = (hash ^ byte as u32).wrapping_mul(0x0100_0193);
    }
    hash
}

pub fn align(len: usize) -> usize {
    (len + 3) & !3
}

fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

pub fn part_a(block_size_log2: u8, erases: u32) -> [u8; 16] {
    let mut a = [0xff; 16];
    a[..4].copy_from_slice(&MAGIC);
    a[4] = VERSION;
    a[5] = block_size_log2;
    a[8..12].copy_from_slice(&erases.to_le_bytes());
    let crc = crc32(&[&a[..12]]);
    a[12..].copy_from_slice(&crc.to_le_bytes());
    a
}

pub fn part_b(kind: u8, depth: u8, sequence: u32, prefix: u32) -> [u8; 16] {
    let mut b = [0xff; 16];
    b[0] = kind;
    b[1] = depth;
    b[4..8].copy_from_slice(&sequence.to_le_bytes());
    b[8..12].copy_from_slice(&prefix.to_le_bytes());
    let crc = crc32(&[&b[..12]]);
    b[12..].copy_from_slice(&crc.to_le_bytes());
    b
}

pub struct PartA {
    pub version: u8,
    pub block_size_log2: u8,
    pub erases: u32,
}

pub struct PartB {
    pub kind: u8,
    pub depth: u8,
    pub sequence: u32,
    pub prefix: u32,
}

pub fn parse_a(header: &[u8]) -> Option<PartA> {
    let a = &header[..16];
    (a[..4] == MAGIC && word(a, 12) == crc32(&[&a[..12]]))
        .then(|| PartA { version: a[4], block_size_log2: a[5], erases: word(a, 8) })
}

pub fn parse_b(header: &[u8]) -> Option<PartB> {
    let b = &header[16..32];
    (word(b, 12) == crc32(&[&b[..12]]))
        .then(|| PartB { kind: b[0], depth: b[1], sequence: word(b, 4), prefix: word(b, 8) })
}

pub fn record(kind: u8, namespace: u8, key: &[u8], hash: u32, value: &[u8], state: u8) -> Vec<u8> {
    let mut out = Vec::with_capacity(align(RECORD_HEADER + key.len() + value.len()));
    out.push(state);
    out.push(kind);
    out.push(namespace);
    out.push(key.len() as u8);
    out.extend((value.len() as u16).to_le_bytes());
    out.extend((hash as u16).to_le_bytes());
    let crc = crc32(&[&out[1..8], key, value]);
    out.extend(crc.to_le_bytes());
    out.extend_from_slice(key);
    out.extend_from_slice(value);
    out.resize(align(out.len()), 0xff);
    out
}

/// A record of the directory, which has no key.
pub fn directory_record(kind: u8, contents: &[u8], state: u8) -> Vec<u8> {
    record(kind, 0xff, &[], 0xffff, contents, state)
}

pub struct Record<'a> {
    pub offset: usize,
    pub state: u8,
    pub kind: u8,
    pub namespace: u8,
    pub hash16: u16,
    pub key: &'a [u8],
    pub value: &'a [u8],
}

impl Record<'_> {
    pub fn size(&self) -> usize {
        align(RECORD_HEADER + self.key.len() + self.value.len())
    }

    pub fn is_intact(&self, bytes: &[u8]) -> bool {
        let h = &bytes[self.offset..self.offset + RECORD_HEADER];
        crc32(&[&h[1..8], self.key, self.value]) == word(h, 8)
    }
}

/// The records of a block, given it from its start, and where they end. `torn`
/// is set if one was being written when power was lost.
pub struct Records<'a> {
    bytes: &'a [u8],
    at: usize,
    checked: bool,
    pub torn: bool,
}

impl<'a> Records<'a> {
    /// Checking the CRC of each.
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: HEADER_SIZE, checked: true, torn: false }
    }

    /// Without checking, for `bytes` that end where the checked records did:
    /// only the last record written can be torn.
    pub fn unchecked(bytes: &'a [u8]) -> Self {
        Self { bytes, at: HEADER_SIZE, checked: false, torn: false }
    }

    pub fn end(&self) -> usize {
        self.at
    }
}

impl<'a> Iterator for Records<'a> {
    type Item = Record<'a>;

    fn next(&mut self) -> Option<Record<'a>> {
        let bytes = self.bytes;
        let at = self.at;
        if self.torn || at + RECORD_HEADER > bytes.len() || bytes[at] == ERASED {
            return None;
        }
        let h = &bytes[at..at + RECORD_HEADER];
        let key_len = h[3] as usize;
        let value_len = u16::from_le_bytes([h[4], h[5]]) as usize;
        let end = at + RECORD_HEADER + key_len + value_len;
        if end > bytes.len() {
            self.torn = true;
            return None;
        }
        let key = &bytes[at + RECORD_HEADER..at + RECORD_HEADER + key_len];
        let value = &bytes[at + RECORD_HEADER + key_len..end];
        if self.checked && crc32(&[&h[1..8], key, value]) != word(h, 8) {
            self.torn = true;
            return None;
        }
        self.at = align(end).min(bytes.len());
        Some(Record {
            offset: at,
            state: h[0],
            kind: h[1],
            namespace: h[2],
            hash16: u16::from_le_bytes([h[6], h[7]]),
            key,
            value,
        })
    }
}

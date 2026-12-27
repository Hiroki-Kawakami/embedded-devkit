/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The packets of the console, which docs/console.md describes. The tools of the
 * host compile this file too, so it depends on nothing.
 */

/// The most that a packet has besides its kind and checksum. The frame of a
/// packet of this size needs a single byte for its encoding.
pub const MAX_CONTENT: usize = 251;
/// Between two zeros: a byte of the encoding, the kind, the content and the
/// checksum.
pub const MAX_SEGMENT: usize = MAX_CONTENT + 4;
pub const MAX_FRAME: usize = MAX_SEGMENT + 2;

/// A record's address, the time in microseconds, and the arguments.
pub const LOG: u8 = 1;
/// As `LOG`, but it goes on. The last byte is the number of the line.
pub const LOG_BEGIN: u8 = 2;
/// More of a line: its number, that of the part from 1 on, and arguments.
pub const LOG_PART: u8 = 3;
pub const LOG_END: u8 = 4;
/// How many logs were lost before this.
pub const DROPPED: u8 = 5;
/// Bytes of the program's standard input or output.
pub const STDIO: u8 = 6;
/// The number of a request, one of `REQUEST_PART` to `ANSWER_DATA`, and what
/// that has.
pub const COMMAND: u8 = 7;
/// From the program: a state, the time in microseconds, and the build ID of
/// its ELF file. From the host, with nothing: asks for one.
pub const STATUS: u8 = 8;

/// The parts together, and the last one, are the length of a command's name in a
/// byte, the name, and its arguments: `ARG_FALSE`, `ARG_TRUE`, `ARG_UNSIGNED`,
/// `ARG_I64` for what is negative, `ARG_F64` and `ARG_STR`.
pub const REQUEST_PART: u8 = 0;
pub const REQUEST: u8 = 1;
pub const MAX_REQUEST: usize = 1024;
pub const ANSWER_PART: u8 = 2;
/// The end: how many bytes of text and data came before, in 4 bytes, and the
/// rest of the text.
pub const ANSWER_OK: u8 = 3;
pub const ANSWER_ERROR: u8 = 4;
/// More of the data.
pub const ANSWER_DATA: u8 = 5;
pub const MAX_ANSWER_PART: usize = MAX_CONTENT - 2;
pub const MAX_ANSWER_END: usize = MAX_ANSWER_PART - 4;

/// The program has just started, and takes no packets yet.
pub const STARTING: u8 = 0;
/// It takes packets from now on.
pub const READY: u8 = 1;
/// It was asked.
pub const RUNNING: u8 = 2;

/// The arguments of a log. After `ARG_TEXT`, which is formatted already, and
/// `ARG_STR`, there is text up to `ARG_END`, which UTF-8 does not use.
pub const ARG_TEXT: u8 = 0;
pub const ARG_STR: u8 = 1;
pub const ARG_FALSE: u8 = 2;
pub const ARG_TRUE: u8 = 3;
/// A varint, as `ARG_UNSIGNED`.
pub const ARG_CHAR: u8 = 4;
pub const ARG_UNSIGNED: u8 = 5;
/// Signed integers by their size, as zigzag varints.
pub const ARG_I8: u8 = 6;
pub const ARG_I16: u8 = 7;
pub const ARG_I32: u8 = 8;
pub const ARG_I64: u8 = 9;
/// Little-endian.
pub const ARG_F32: u8 = 10;
pub const ARG_F64: u8 = 11;
pub const ARG_END: u8 = 0xff;

/// The section of an ELF file that has the record of each log: its line, level,
/// the lengths of its module and format, and these two.
pub const RECORDS: &str = ".devkit_log";
pub const RECORD_HEADER: usize = 9;

/// The section with the schema of each command: a length of 2 bytes, and text.
pub const SCHEMAS: &str = ".devkit_command";
/// In the data of `help`, after the length of a command's name in a byte, and
/// the name: the address in `SCHEMAS` in 4 bytes, or a schema as it is there.
pub const SCHEMA_ADDRESS: u8 = 0;
pub const SCHEMA_TEXT: u8 = 1;

pub const MAX_VARINT: usize = 10;

/// Writes `value` to the start of `out`, 7 bits a byte from the lowest on, and
/// returns how long it is.
pub fn varint(mut value: u64, out: &mut [u8; MAX_VARINT]) -> usize {
    let mut len = 0;
    loop {
        out[len] = value as u8 & 0x7f;
        value >>= 7;
        len += 1;
        if value == 0 {
            return len;
        }
        out[len - 1] |= 0x80;
    }
}

pub fn zigzag(value: i64) -> u64 {
    (value << 1 ^ value >> 63) as u64
}

pub fn unzigzag(value: u64) -> i64 {
    (value >> 1) as i64 ^ -(value as i64 & 1)
}

const CRC_START: u16 = 0xffff;

/// CRC-16/IBM-3740, by half bytes.
fn crc(mut crc: u16, bytes: &[u8]) -> u16 {
    const TABLE: [u16; 16] = [
        0x0000, 0x1021, 0x2042, 0x3063, 0x4084, 0x50a5, 0x60c6, 0x70e7, 0x8108, 0x9129, 0xa14a, 0xb16b, 0xc18c, 0xd1ad,
        0xe1ce, 0xf1ef,
    ];
    for &byte in bytes {
        crc = crc << 4 ^ TABLE[usize::from(crc >> 12 ^ u16::from(byte >> 4))];
        crc = crc << 4 ^ TABLE[usize::from(crc >> 12 ^ u16::from(byte & 0xf))];
    }
    crc
}

const KIND: usize = 2;
const CONTENT: usize = KIND + 1;

/// A packet that is being made, in the place that its frame takes.
pub struct Frame {
    bytes: [u8; MAX_FRAME],
    end: usize,
}

impl Frame {
    pub fn new(kind: u8) -> Self {
        let mut bytes = [0; MAX_FRAME];
        bytes[KIND] = kind;
        Self { bytes, end: CONTENT }
    }

    pub fn set_kind(&mut self, kind: u8) {
        self.bytes[KIND] = kind;
    }

    pub fn is_empty(&self) -> bool {
        self.end == CONTENT
    }

    pub fn room(&self) -> usize {
        CONTENT + MAX_CONTENT - self.end
    }

    /// Adds as much of `data` as there is room for, and returns how much.
    pub fn push(&mut self, data: &[u8]) -> usize {
        let len = data.len().min(self.room());
        self.bytes[self.end..][..len].copy_from_slice(&data[..len]);
        self.end += len;
        len
    }

    /// What to send. The frame cannot be used after this.
    pub fn finish(&mut self) -> &[u8] {
        let sum = crc(CRC_START, &self.bytes[KIND..self.end]);
        self.bytes[self.end..][..2].copy_from_slice(&sum.to_le_bytes());
        let end = self.end + 2;
        let mut code = 1;
        for at in KIND..end {
            if self.bytes[at] == 0 {
                self.bytes[code] = (at - code) as u8;
                code = at;
            }
        }
        self.bytes[code] = (end - code) as u8;
        self.bytes[end] = 0;
        &self.bytes[..=end]
    }
}

/// The kind and the content of a packet, from what was between two zeros, which
/// this changes. `None` if it is damaged or something else.
pub fn decode(segment: &mut [u8]) -> Option<(u8, &[u8])> {
    if !(4..=MAX_SEGMENT).contains(&segment.len()) {
        return None;
    }
    let mut code = 0;
    while code < segment.len() {
        let next = code + usize::from(segment[code]);
        if next == code {
            return None;
        }
        segment[code] = 0;
        code = next;
    }
    if code != segment.len() {
        return None;
    }
    let (packet, sum) = segment[1..].split_at(segment.len() - 3);
    (crc(CRC_START, packet).to_le_bytes() == sum).then(|| (packet[0], &packet[1..]))
}

/// Cuts what is received at its zeros, for `decode`.
pub struct Segment {
    bytes: [u8; MAX_SEGMENT],
    len: usize,
}

impl Segment {
    pub const fn new() -> Self {
        Self { bytes: [0; MAX_SEGMENT], len: 0 }
    }

    /// Returns a packet once its last byte is given.
    pub fn push(&mut self, byte: u8) -> Option<(u8, &[u8])> {
        if byte != 0 {
            // One that is too long is not decoded.
            if let Some(slot) = self.bytes.get_mut(self.len) {
                *slot = byte;
            }
            self.len = (self.len + 1).min(MAX_SEGMENT + 1);
            return None;
        }
        let len = core::mem::take(&mut self.len);
        decode(self.bytes.get_mut(..len)?)
    }
}

impl Default for Segment {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(kind: u8, content: &[u8]) -> Vec<u8> {
        let mut frame = Frame::new(kind);
        assert_eq!(frame.push(content), content.len());
        frame.finish().to_vec()
    }

    #[test]
    fn checksum_is_the_one_that_is_documented() {
        assert_eq!(crc(CRC_START, b"123456789"), 0x29b1);
    }

    #[test]
    fn frames_have_no_zeros_inside() {
        let contents = [
            vec![],
            vec![0],
            vec![0; MAX_CONTENT],
            vec![1; MAX_CONTENT],
            (0..MAX_CONTENT).map(|i| (i % 7) as u8).collect(),
            b"text".to_vec(),
        ];
        let mut segment = Segment::new();
        for content in contents {
            let frame = frame(LOG, &content);
            assert!(frame.len() == content.len() + 6 && frame.len() <= MAX_FRAME);
            assert_eq!(frame.iter().filter(|&&byte| byte == 0).count(), 2);
            assert!(frame[..frame.len() - 1].iter().all(|&byte| segment.push(byte).is_none()));
            assert_eq!(segment.push(0), Some((LOG, &content[..])));
        }
        let mut frame = Frame::new(LOG);
        assert_eq!(frame.push(&[1; 300]), MAX_CONTENT);
        assert_eq!((frame.room(), frame.push(&[1])), (0, 0));
    }

    #[test]
    fn what_is_damaged_is_left_out() {
        let good = frame(STDIO, b"a\0bc");
        for at in 1..good.len() - 1 {
            for bit in 0..8 {
                let mut bad = good.clone();
                bad[at] ^= 1 << bit;
                let mut segment = Segment::new();
                assert!(bad.iter().all(|&byte| segment.push(byte).is_none()), "{at} {bit}");
                let after: Vec<_> = good.iter().filter_map(|&b| segment.push(b).map(|(k, c)| (k, c.to_vec()))).collect();
                assert_eq!(after, [(STDIO, b"a\0bc".to_vec())]);
            }
        }
        let mut segment = Segment::new();
        assert!([5; 1000].iter().chain(&[0]).all(|&byte| segment.push(byte).is_none()));
        assert!(good.iter().any(|&byte| segment.push(byte).is_some()));
    }

    #[test]
    fn integers_take_the_bytes_they_need() {
        let mut out = [0; MAX_VARINT];
        for (value, bytes) in [(0, &[0][..]), (127, &[127]), (128, &[0x80, 1]), (300, &[0xac, 2])] {
            let len = varint(value, &mut out);
            assert_eq!(&out[..len], bytes);
        }
        assert_eq!(varint(u64::MAX, &mut out), MAX_VARINT);
        assert_eq!([0, -1, 1, i64::MIN, i64::MAX].map(zigzag), [0, 1, 2, u64::MAX, u64::MAX - 1]);
    }
}

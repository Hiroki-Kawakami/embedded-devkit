/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The SCSI commands of direct access devices, of SPC-4 and SBC-3.
 */

pub const TEST_UNIT_READY: u8 = 0x00;
pub const REQUEST_SENSE: u8 = 0x03;
pub const INQUIRY: u8 = 0x12;
pub const MODE_SENSE_6: u8 = 0x1a;
pub const START_STOP_UNIT: u8 = 0x1b;
pub const PREVENT_ALLOW_REMOVAL: u8 = 0x1e;
pub const READ_FORMAT_CAPACITIES: u8 = 0x23;
pub const READ_CAPACITY_10: u8 = 0x25;
pub const READ_10: u8 = 0x28;
pub const WRITE_10: u8 = 0x2a;
pub const VERIFY_10: u8 = 0x2f;
pub const SYNCHRONIZE_CACHE_10: u8 = 0x35;
pub const MODE_SENSE_10: u8 = 0x5a;
pub const READ_16: u8 = 0x88;
pub const WRITE_16: u8 = 0x8a;
pub const SYNCHRONIZE_CACHE_16: u8 = 0x91;
pub const SERVICE_ACTION_IN_16: u8 = 0x9e;

/// Of `SERVICE_ACTION_IN_16`.
pub const READ_CAPACITY_16: u8 = 0x10;

pub const START: u8 = 0x01;
pub const LOAD_EJECT: u8 = 0x02;

pub const TYPE_DISK: u8 = 0x00;
pub const TYPE_OPTICAL_DISK: u8 = 0x07;

pub const PAGE_CACHING: u8 = 0x08;
pub const PAGE_ALL: u8 = 0x3f;
/// In the byte of a mode sense header that is for the device type.
pub const WRITE_PROTECTED: u8 = 0x80;
/// In the third byte of the caching page.
pub const WRITE_CACHE_ENABLED: u8 = 0x04;

pub const NOT_READY: u8 = 0x02;
pub const MEDIUM_ERROR: u8 = 0x03;
pub const ILLEGAL_REQUEST: u8 = 0x05;
pub const UNIT_ATTENTION: u8 = 0x06;
pub const DATA_PROTECT: u8 = 0x07;
pub const ABORTED_COMMAND: u8 = 0x0b;

pub const SENSE_BYTES: usize = 18;
const SENSE_CURRENT: u8 = 0x70;
const SENSE_DESCRIPTORS: u8 = 0x72;

/// Why a command failed: the key, and the additional code with its qualifier.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Sense {
    pub key: u8,
    pub code: u8,
    pub qualifier: u8,
}

impl Sense {
    pub const NONE: Self = Self::new(0, 0, 0);
    pub const BECOMING_READY: Self = Self::new(NOT_READY, 0x04, 0x01);
    pub const NEEDS_START: Self = Self::new(NOT_READY, 0x04, 0x02);
    pub const NO_MEDIUM: Self = Self::new(NOT_READY, 0x3a, 0x00);
    pub const WRITE_ERROR: Self = Self::new(MEDIUM_ERROR, 0x0c, 0x00);
    pub const READ_ERROR: Self = Self::new(MEDIUM_ERROR, 0x11, 0x00);
    pub const UNKNOWN_COMMAND: Self = Self::new(ILLEGAL_REQUEST, 0x20, 0x00);
    pub const OUT_OF_RANGE: Self = Self::new(ILLEGAL_REQUEST, 0x21, 0x00);
    pub const INVALID_FIELD: Self = Self::new(ILLEGAL_REQUEST, 0x24, 0x00);
    pub const UNKNOWN_LUN: Self = Self::new(ILLEGAL_REQUEST, 0x25, 0x00);
    pub const WRITE_PROTECTED: Self = Self::new(DATA_PROTECT, 0x27, 0x00);
    pub const MEDIUM_CHANGED: Self = Self::new(UNIT_ATTENTION, 0x28, 0x00);

    const fn new(key: u8, code: u8, qualifier: u8) -> Self {
        Self { key, code, qualifier }
    }

    pub fn to_bytes(self) -> [u8; SENSE_BYTES] {
        let mut bytes = [0; SENSE_BYTES];
        bytes[0] = SENSE_CURRENT;
        bytes[2] = self.key;
        bytes[7] = SENSE_BYTES as u8 - 8;
        bytes[12] = self.code;
        bytes[13] = self.qualifier;
        bytes
    }

    /// `None` if it is no sense data.
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let at = |index: usize| bytes.get(index).copied().unwrap_or(0);
        match at(0) & 0x7e {
            SENSE_CURRENT if bytes.len() > 2 => Some(Self::new(at(2) & 0x0f, at(12), at(13))),
            SENSE_DESCRIPTORS if bytes.len() > 3 => Some(Self::new(at(1) & 0x0f, at(2), at(3))),
            _ => None,
        }
    }
}

/// The numbers of a command, big-endian as all of them.
pub fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_be_bytes(bytes[at..at + 2].try_into().unwrap())
}

pub fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap())
}

pub fn u64_at(bytes: &[u8], at: usize) -> u64 {
    u64::from_be_bytes(bytes[at..at + 8].try_into().unwrap())
}

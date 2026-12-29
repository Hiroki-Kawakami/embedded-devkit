/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the blocks of a card are that is a directory of the host. The simulator
 * compiles this file too, so it depends on nothing.
 *
 * A request is written from `REQUEST` on, in one write or in several that follow
 * each other, and is carried out by the end of the last. Its response is read
 * from `RESPONSE` on. Both are a block of fields, little-endian, and then the
 * data that they have.
 */

pub const BLOCK: usize = 512;
/// Block 0 starts with this.
pub const MARK: &[u8] = b"devkit simulator: a directory, 1";
pub const REQUEST: u64 = 1;
pub const RESPONSE: u64 = REQUEST + MESSAGE_BLOCKS;
pub const BLOCKS: u64 = RESPONSE + MESSAGE_BLOCKS;
const MESSAGE_BLOCKS: u64 = 1 + (MAX_DATA / BLOCK) as u64;
/// Of a request or a response, in bytes.
pub const MAX_DATA: usize = 32 * 1024;

/// Forgets all handles.
pub const START: u32 = 1;
/// As `handle`, which the program chooses, by `flags`: the path. The response
/// is that of `METADATA`.
pub const OPEN: u32 = 2;
pub const OPEN_DIRECTORY: u32 = 3;
/// The entry with the index `offset`: its name, and the fields of `METADATA`.
/// `NOT_FOUND` after the last.
pub const ENTRY: u32 = 4;
/// Of the path.
pub const METADATA: u32 = 5;
/// Of `handle`.
pub const HANDLE_METADATA: u32 = 6;
/// Up to `count` bytes from `offset` on.
pub const READ: u32 = 7;
/// The data to `offset`, or to the end with `AT_END`. The response has the
/// offset after it in `len`.
pub const WRITE: u32 = 8;
pub const SET_LEN: u32 = 9;
pub const SYNC: u32 = 10;
pub const CREATE_DIRECTORY: u32 = 11;
pub const REMOVE_FILE: u32 = 12;
pub const REMOVE_DIRECTORY: u32 = 13;
/// From the path that the first `count` bytes are to that of the rest.
pub const RENAME: u32 = 14;

pub const WRITABLE: u32 = 1 << 0;
pub const CREATE: u32 = 1 << 1;
pub const CREATE_NEW: u32 = 1 << 2;
pub const TRUNCATE: u32 = 1 << 3;
pub const AT_END: u32 = 1 << 4;

pub const OK: u32 = 0;
pub const FAILED: u32 = 1;
pub const NOT_FOUND: u32 = 2;
pub const ALREADY_EXISTS: u32 = 3;
pub const NOT_A_DIRECTORY: u32 = 4;
pub const IS_A_DIRECTORY: u32 = 5;
pub const DIRECTORY_NOT_EMPTY: u32 = 6;
pub const PERMISSION_DENIED: u32 = 7;
pub const READ_ONLY: u32 = 8;
pub const INVALID_INPUT: u32 = 9;
pub const INVALID_FILENAME: u32 = 10;
pub const STORAGE_FULL: u32 = 11;
pub const FILE_TOO_LARGE: u32 = 12;
pub const IN_USE: u32 = 13;

pub const FILE: u32 = 0;
pub const DIRECTORY: u32 = 1;

/// How many handles a request can close.
pub const MAX_CLOSED: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Request {
    pub operation: u32,
    pub handle: u32,
    pub flags: u32,
    pub count: u32,
    pub offset: u64,
    /// Of the data.
    pub len: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Response {
    pub status: u32,
    pub kind: u32,
    pub len: u64,
    /// In seconds since 1970, or `i64::MIN` if it is not known.
    pub modified: i64,
    /// Of the data.
    pub data_len: u32,
}

fn put<const N: usize>(block: &mut [u8], at: usize, value: [u8; N]) {
    block[at..at + N].copy_from_slice(&value);
}

fn get<const N: usize>(block: &[u8], at: usize) -> [u8; N] {
    let mut value = [0; N];
    value.copy_from_slice(&block[at..at + N]);
    value
}

impl Request {
    /// With up to `MAX_CLOSED` handles to forget first.
    pub fn write(&self, closed: &[u32], block: &mut [u8]) {
        let words = [self.operation, self.handle, self.flags, self.count, self.len, closed.len() as u32];
        words.iter().enumerate().for_each(|(i, word)| put(block, i * 4, word.to_le_bytes()));
        put(block, 24, self.offset.to_le_bytes());
        closed.iter().enumerate().for_each(|(i, handle)| put(block, 32 + i * 4, handle.to_le_bytes()));
    }

    pub fn read(block: &[u8]) -> Self {
        let word = |at| u32::from_le_bytes(get(block, at));
        Self {
            operation: word(0),
            handle: word(4),
            flags: word(8),
            count: word(12),
            len: word(16),
            offset: u64::from_le_bytes(get(block, 24)),
        }
    }

    pub fn closed(block: &[u8]) -> impl Iterator<Item = u32> {
        let word = |at| u32::from_le_bytes(get(block, at));
        (0..MAX_CLOSED.min(word(20) as usize)).map(move |i| word(32 + i * 4))
    }
}

impl Response {
    pub fn write(&self, block: &mut [u8]) {
        put(block, 0, self.status.to_le_bytes());
        put(block, 4, self.kind.to_le_bytes());
        put(block, 8, self.len.to_le_bytes());
        put(block, 16, self.modified.to_le_bytes());
        put(block, 24, self.data_len.to_le_bytes());
    }

    pub fn read(block: &[u8]) -> Self {
        Self {
            status: u32::from_le_bytes(get(block, 0)),
            kind: u32::from_le_bytes(get(block, 4)),
            len: u64::from_le_bytes(get(block, 8)),
            modified: i64::from_le_bytes(get(block, 16)),
            data_len: u32::from_le_bytes(get(block, 24)),
        }
    }
}

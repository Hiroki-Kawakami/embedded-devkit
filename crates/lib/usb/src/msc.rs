/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Mass storage: drives and card readers, by the bulk-only transport 1.0, which
 * carries SCSI commands.
 */

pub mod device;
pub mod host;
mod scsi;

const CLASS_STORAGE: u8 = 0x08;
const SUBCLASS_SCSI: u8 = 0x06;
const PROTOCOL_BULK_ONLY: u8 = 0x50;

const REQ_RESET: u8 = 0xff;
const REQ_GET_MAX_LUN: u8 = 0xfe;

const COMMAND_SIGNATURE: [u8; 4] = *b"USBC";
const STATUS_SIGNATURE: [u8; 4] = *b"USBS";
const COMMAND_BYTES: usize = 31;
const STATUS_BYTES: usize = 13;

/// What each transfer starts with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Command {
    tag: u32,
    /// Of the data that follows, which is for the host if `is_in`.
    length: u32,
    is_in: bool,
    lun: u8,
    /// Zeros after the end.
    block: [u8; 16],
    block_len: u8,
}

impl Command {
    fn to_bytes(self) -> [u8; COMMAND_BYTES] {
        let mut bytes = [0; COMMAND_BYTES];
        bytes[..4].copy_from_slice(&COMMAND_SIGNATURE);
        bytes[4..8].copy_from_slice(&self.tag.to_le_bytes());
        bytes[8..12].copy_from_slice(&self.length.to_le_bytes());
        bytes[12] = u8::from(self.is_in) << 7;
        bytes[13] = self.lun;
        bytes[14] = self.block_len;
        bytes[15..].copy_from_slice(&self.block);
        bytes
    }

    fn parse(bytes: &[u8]) -> Option<Self> {
        let bytes: &[u8; COMMAND_BYTES] = bytes.try_into().ok()?;
        let word = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        let is_valid = bytes[..4] == COMMAND_SIGNATURE && bytes[13] < 16 && (1..=16).contains(&bytes[14]);
        let mut block = [0; 16];
        let len = usize::from(bytes[14]).min(block.len());
        block[..len].copy_from_slice(&bytes[15..15 + len]);
        is_valid.then_some(Self {
            tag: word(4),
            length: word(8),
            is_in: bytes[12] & 0x80 != 0,
            lun: bytes[13],
            block,
            block_len: bytes[14],
        })
    }
}

/// What each transfer ends with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Status {
    tag: u32,
    /// How much less there was of the data than the command said.
    residue: u32,
    result: CommandResult,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum CommandResult {
    Passed = 0,
    /// The sense data tells why.
    Failed = 1,
    /// The two sides do not agree on the data.
    PhaseError = 2,
}

impl Status {
    fn to_bytes(self) -> [u8; STATUS_BYTES] {
        let mut bytes = [0; STATUS_BYTES];
        bytes[..4].copy_from_slice(&STATUS_SIGNATURE);
        bytes[4..8].copy_from_slice(&self.tag.to_le_bytes());
        bytes[8..12].copy_from_slice(&self.residue.to_le_bytes());
        bytes[12] = self.result as u8;
        bytes
    }

    fn parse(bytes: &[u8]) -> Option<Self> {
        let bytes: &[u8; STATUS_BYTES] = bytes.try_into().ok()?;
        let word = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        let results = [CommandResult::Passed, CommandResult::Failed, CommandResult::PhaseError];
        let result = *results.get(usize::from(bytes[12]))?;
        (bytes[..4] == STATUS_SIGNATURE).then(|| Self { tag: word(4), residue: word(8), result })
    }
}

#[cfg(test)]
mod tests;

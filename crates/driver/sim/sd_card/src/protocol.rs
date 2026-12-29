/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Where the slot for SD cards is and its registers. The simulator compiles this
 * file too, so it depends on nothing.
 */

pub const ADDRESS: usize = 0x1000_8000;
/// Its source at the PLIC, which is on while `EVENTS` is not 0.
pub const INTERRUPT: usize = 5;

/// Writing 1 tells that the program uses it.
pub const ENABLE: usize = 0x00;
/// What happened. Writing clears the bits that are 1.
pub const EVENTS: usize = 0x04;
/// Another number for each card that is inserted, and 0 without one.
pub const CARD: usize = 0x08;
/// Of the card that is there.
pub const BLOCKS_LOW: usize = 0x0c;
pub const BLOCKS_HIGH: usize = 0x10;
pub const READ_ONLY: usize = 0x14;

/// What a transfer is of: the number of the card, its first block, how many,
/// and the address in memory.
pub const TRANSFER_CARD: usize = 0x20;
pub const TRANSFER_BLOCK_LOW: usize = 0x24;
pub const TRANSFER_BLOCK_HIGH: usize = 0x28;
pub const TRANSFER_COUNT: usize = 0x2c;
pub const TRANSFER_ADDRESS: usize = 0x30;
/// Writing starts the transfer, while there is no other. What is written to
/// the card is read from memory at once.
pub const COMMAND: usize = 0x34;
/// Writing gives up the transfer: memory is not written any more, but the card
/// may still be. The next transfer comes after that.
pub const CANCEL: usize = 0x38;
/// Of the last transfer.
pub const STATUS: usize = 0x3c;

pub const EVENT_DONE: u32 = 1 << 0;
pub const EVENT_CARD: u32 = 1 << 1;

pub const COMMAND_READ: u32 = 1;
pub const COMMAND_WRITE: u32 = 2;

pub const STATUS_OK: u32 = 0;
pub const STATUS_RUNNING: u32 = 1;
pub const STATUS_FAILED: u32 = 2;
/// The card of the transfer is gone.
pub const STATUS_REMOVED: u32 = 3;

pub const BLOCK: usize = 512;

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Where the devices of the virtual SoC are and their registers. The simulator
 * compiles this file too, so it depends on nothing.
 */

/// RISC-V ACLINT.
pub const ACLINT: usize = 0x0200_0000;
/// One word for each hart.
pub const ACLINT_MSIP: usize = 0x0000;
/// Two words for each hart.
pub const ACLINT_MTIMECMP: usize = 0x4000;
/// Two words, in microseconds.
pub const ACLINT_MTIME: usize = 0xbff8;

/// RISC-V PLIC. Context n is hart n in machine mode.
pub const PLIC: usize = 0x0c00_0000;
pub const PLIC_PRIORITY: usize = 0x0000;
pub const PLIC_PENDING: usize = 0x1000;
pub const PLIC_ENABLE: usize = 0x2000;
pub const PLIC_ENABLE_STRIDE: usize = 0x80;
pub const PLIC_THRESHOLD: usize = 0x20_0000;
pub const PLIC_CLAIM: usize = 0x20_0004;
pub const PLIC_CONTEXT_STRIDE: usize = 0x1000;

/// Each device has a window of this size, and takes accesses of whole words.
pub const WINDOW: usize = 0x1000;

pub const CONSOLE: usize = 0x1000_0000;
/// Writing sends the lowest byte.
pub const CONSOLE_TX: usize = 0x00;

pub const SYSTEM: usize = 0x1000_1000;
/// Writing ends the simulator, with this exit status.
pub const SYSTEM_EXIT: usize = 0x00;
/// Writing starts the program again, as after power-on but with the flash as
/// it is.
pub const SYSTEM_RESET: usize = 0x04;
/// One word for each hart: writing an address starts the hart there, once.
pub const SYSTEM_START: usize = 0x10;

pub const RANDOM: usize = 0x1000_2000;
/// Another random word at each read.
pub const RANDOM_DATA: usize = 0x00;

pub const FLASH: usize = 0x1000_3000;
/// Writing carries out one of `FLASH_ERASE` and `FLASH_PROGRAM` before the
/// write ends.
pub const FLASH_COMMAND: usize = 0x00;
/// In bytes from the start of the flash.
pub const FLASH_OFFSET: usize = 0x04;
/// Where the data to program is in memory.
pub const FLASH_ADDRESS: usize = 0x08;
/// 1 if the last command succeeded, else 0.
pub const FLASH_STATUS: usize = 0x0c;
/// Sets the bits of the sector at the offset.
pub const FLASH_ERASE: u32 = 1;
/// Clears the bits of the page at the offset that are 0 in the data.
pub const FLASH_PROGRAM: u32 = 2;
pub const FLASH_SECTOR: usize = 0x1000;
pub const FLASH_PAGE: usize = 0x100;

/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Where the USB host controller is and its registers. The simulator compiles
 * this file too, so it depends on nothing.
 */

pub const ADDRESS: usize = 0x1000_b000;
/// Its source at the PLIC, which is on while `EVENTS` is not 0.
pub const INTERRUPT: usize = 8;

/// 1 looks for a device, 0 lets go of it.
pub const ENABLE: usize = 0x00;
/// 1 while there is a device.
pub const CONNECTED: usize = 0x04;
/// What happened. Writing clears the bits that are 1.
pub const EVENTS: usize = 0x08;
/// Reading takes the oldest thing that happened at the port, or is `PORT_NONE`.
pub const PORT: usize = 0x0c;
/// Writing 1 resets the bus, after which there can be transfers. Reading is
/// `RESET_RUNNING`, or what came of it.
pub const RESET: usize = 0x10;
/// Of the device, once the bus was reset.
pub const SPEED: usize = 0x14;
/// Reading takes the slots whose transfers ended, a bit for each.
pub const DONE: usize = 0x18;

/// For transfers, each in a slot of its own. Those of the same endpoint are
/// done in the order in which they were started.
pub const SLOTS: usize = 0x400;
pub const SLOT_STRIDE: usize = 0x20;
pub const SLOT_COUNT: usize = 32;

/// With bit 7 set for transfers from the device, also of the endpoint 0.
pub const SLOT_ENDPOINT: usize = 0x00;
/// Memory is only accessed while the transfer runs.
pub const SLOT_BUFFER: usize = 0x04;
pub const SLOT_LENGTH: usize = 0x08;
/// The two words of the SETUP, for the endpoint 0.
pub const SLOT_SETUP_LOW: usize = 0x0c;
pub const SLOT_SETUP_HIGH: usize = 0x10;
/// `COMMAND_START`, `COMMAND_START_ZERO` or `COMMAND_CANCEL`.
pub const SLOT_COMMAND: usize = 0x14;
/// Of the last transfer.
pub const SLOT_STATUS: usize = 0x18;
/// How much the last transfer moved.
pub const SLOT_MOVED: usize = 0x1c;

/// `PORT` or `RESET` changed.
pub const EVENT_PORT: u32 = 1 << 0;
pub const EVENT_DONE: u32 = 1 << 1;

pub const PORT_NONE: u32 = 0;
pub const PORT_CONNECTED: u32 = 1;
pub const PORT_DISCONNECTED: u32 = 2;

pub const RESET_RUNNING: u32 = 1;
pub const RESET_OK: u32 = 2;
/// There is no device.
pub const RESET_CLOSED: u32 = 3;

pub const SPEED_LOW: u32 = 0;
pub const SPEED_FULL: u32 = 1;
pub const SPEED_HIGH: u32 = 2;

pub const COMMAND_START: u32 = 1;
/// With a zero-length packet after a full one that is the last.
pub const COMMAND_START_ZERO: u32 = 2;
/// Nothing if no transfer runs.
pub const COMMAND_CANCEL: u32 = 3;

pub const STATUS_RUNNING: u32 = 1;
pub const STATUS_OK: u32 = 2;
pub const STATUS_STALL: u32 = 3;
pub const STATUS_OVERFLOW: u32 = 4;
pub const STATUS_ERROR: u32 = 5;
/// The device is gone, or the bus was not reset since it came.
pub const STATUS_CLOSED: u32 = 6;

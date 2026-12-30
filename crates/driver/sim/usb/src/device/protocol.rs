/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Where the USB device controller is and its registers. The simulator compiles
 * this file too, so it depends on nothing.
 */

pub const ADDRESS: usize = 0x1000_a000;
/// Its source at the PLIC, which is on while `EVENTS` is not 0.
pub const INTERRUPT: usize = 7;

/// 1 for a device of high speed, before `CONNECT`.
pub const HIGH_SPEED: usize = 0x00;
/// 1 shows the device to hosts, 0 takes it away.
pub const CONNECT: usize = 0x04;
/// 1 while there is a host.
pub const ATTACHED: usize = 0x08;
/// What happened. Writing clears the bits that are 1.
pub const EVENTS: usize = 0x0c;
/// Reading takes the oldest thing that happened on the bus, or is `BUS_NONE`.
pub const BUS: usize = 0x10;
/// The two words of the SETUP that was taken last.
pub const SETUP_LOW: usize = 0x14;
pub const SETUP_HIGH: usize = 0x18;
/// Reading takes the endpoints whose transfers ended, a bit for each.
pub const DONE: usize = 0x1c;
/// Ends the control transfer of the SETUP that was taken last, by `CONTROL_ACK`
/// or `CONTROL_STALL`. A transfer from the endpoint 0 to the host does so by
/// itself.
pub const CONTROL: usize = 0x20;

/// For each endpoint, by its number, and `IN` more for those to the host.
pub const ENDPOINTS: usize = 0x400;
pub const ENDPOINT_STRIDE: usize = 0x20;
pub const ENDPOINT_COUNT: usize = 32;
pub const IN: usize = 16;

/// Writing opens the endpoint, not stalled, or closes it with 0. The endpoint 0
/// is always open.
pub const ENDPOINT_MAX_PACKET: usize = 0x00;
/// Of the next transfer. Memory is only accessed while it runs.
pub const ENDPOINT_BUFFER: usize = 0x04;
pub const ENDPOINT_LENGTH: usize = 0x08;
/// `COMMAND_START`, `COMMAND_START_ZERO` or `COMMAND_CANCEL`.
pub const ENDPOINT_COMMAND: usize = 0x0c;
/// Of the last transfer.
pub const ENDPOINT_STATUS: usize = 0x10;
/// How much the last transfer got from the host.
pub const ENDPOINT_RECEIVED: usize = 0x14;
/// 1 refuses all transfers of the host.
pub const ENDPOINT_STALL: usize = 0x18;

pub const EVENT_BUS: u32 = 1 << 0;
pub const EVENT_DONE: u32 = 1 << 1;

pub const BUS_NONE: u32 = 0;
pub const BUS_ATTACHED: u32 = 1;
pub const BUS_DETACHED: u32 = 2;
pub const BUS_RESET: u32 = 3;
pub const BUS_SETUP: u32 = 4;

pub const CONTROL_ACK: u32 = 1;
pub const CONTROL_STALL: u32 = 2;

pub const COMMAND_START: u32 = 1;
/// With a zero-length packet after a full one that is the last.
pub const COMMAND_START_ZERO: u32 = 2;
/// Nothing if no transfer runs.
pub const COMMAND_CANCEL: u32 = 3;

pub const STATUS_RUNNING: u32 = 1;
pub const STATUS_OK: u32 = 2;
/// The endpoint is not open, or a later SETUP came.
pub const STATUS_CLOSED: u32 = 3;
